#!/usr/bin/env python3
"""msm-updater: scheduled modpack updates for mc-web-manager.

Runs as mcmanager. Serves a small JSON API on 127.0.0.1:8090 (nginx exposes it at
/__msm/api/) and runs each server's schedule in the background:

  every <interval>, starting at <HH:MM server time>:
    check for a modpack update -> notify only, or install it:
      skip if players are online (optional), warn players in chat (optional),
      back up, stop, update, re-apply server-pack launch fixes, start again (optional)

Panel access uses the dedicated 'auto-updater' account in /etc/msm-updater/credentials.json.
Browser requests are authorised by checking the caller's own panel session (admins only).
State (settings + history) lives in /var/lib/msm-updater/state.json.
"""
import io, zipfile, json, os, re, threading, urllib.parse, time, urllib.request, urllib.error, traceback, datetime
from zoneinfo import ZoneInfo
from http.server import ThreadingHTTPServer, BaseHTTPRequestHandler

PANEL = 'http://127.0.0.1:8081'
CREDS = '/etc/msm-updater/credentials.json'
STATE = '/var/lib/msm-updater/state.json'
SERVERS_JSON = '/opt/mc-web-manager/servers/servers.json'
SERVERS_DIR = '/opt/mc-web-manager/servers'
LISTEN = ('127.0.0.1', 8090)
MIN_INTERVAL = 60
CATCH_UP = 15 * 60          # a missed slot older than this (e.g. after a reboot) is skipped, not run late
HISTORY_MAX = 30
ID_RE = re.compile(r'^[A-Za-z0-9_-][A-Za-z0-9._-]{0,63}$')   # no '.', '..' or hidden names

lock = threading.RLock()
running = set()


def log(*a):
    print(time.strftime('%H:%M:%S'), *a, flush=True)


# ---------------- state ----------------
def load_state():
    try:
        with open(STATE) as f:
            return json.load(f)
    except FileNotFoundError:
        return {'servers': {}}


def save_state(st):
    tmp = STATE + '.tmp'
    fd = os.open(tmp, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600)
    with os.fdopen(fd, 'w') as f:
        json.dump(st, f, indent=1)
    os.replace(tmp, STATE)


state = load_state()


# ---- backup labels (Manual / Before update / Before restore …), shown on the Backup tab
LABEL_RE = re.compile(r'^[\w .:()\-→+]{1,60}$')
BACKUP_NAME_RE = re.compile(r'^[\w.\-]{1,120}\.zip$')


def set_backup_label(sid, name, label):
    if not (name and BACKUP_NAME_RE.match(name) and LABEL_RE.match(label or '')):
        return False
    with lock:
        lab = state.setdefault('backup_labels', {}).setdefault(sid, {})
        lab[name] = label
        if len(lab) > 200:
            for k in sorted(lab)[:len(lab) - 200]:
                del lab[k]
        save_state(state)
    return True


def labelled_backup(sid, label):
    r = panel.call('POST', '/servers/%s/backup' % sid, timeout=1800)
    try:
        set_backup_label(sid, (r or {}).get('backup'), label)
    except Exception:
        pass
    return r


def add_history(sid, kind, text):
    with lock:
        cfg = state['servers'].setdefault(sid, {})
        h = cfg.setdefault('history', [])
        h.insert(0, {'t': int(time.time()), 'kind': kind, 'text': text})
        del h[HISTORY_MAX:]
        save_state(state)
    log(sid, kind, text)


def set_status(sid, text):
    with lock:
        state['servers'].setdefault(sid, {})['status'] = text
        save_state(state)


# ---------------- schedule math ----------------
def parse_hhmm(s):
    m = re.match(r'^(\d{1,2}):(\d{2})$', s or '')
    if not m or int(m.group(1)) > 23 or int(m.group(2)) > 59:
        raise ValueError('start must be HH:MM')
    return int(m.group(1)), int(m.group(2))


def zone(name):
    """The user's time zone (sent by their browser); falls back to the server's own."""
    try:
        return ZoneInfo(name) if name else None
    except Exception:
        return None


def local_dt(epoch, tz):
    return datetime.datetime.fromtimestamp(epoch, tz) if tz else datetime.datetime.fromtimestamp(epoch).astimezone()


def at_time(date, start, tz):
    hh, mm = parse_hhmm(start)
    naive = datetime.datetime(date.year, date.month, date.day, hh, mm)
    return int((naive.replace(tzinfo=tz) if tz else naive.astimezone()).timestamp())


def anchor_for(start, now, tzname=None):
    """Today's start time in the user's time zone, as an epoch."""
    return at_time(local_dt(now, zone(tzname)).date(), start, zone(tzname))


def slot_at_or_before(cfg, now):
    """Most recent scheduled time <= now (None before the first one).
    Whole-day timers keep the same wall-clock time across daylight-saving changes."""
    a, iv = cfg['anchor'], cfg['interval']
    if now < a:
        return None
    tz = zone(cfg.get('tz'))
    if iv % 86400 == 0:
        days = iv // 86400
        d0 = local_dt(a, tz).date()
        k = (local_dt(now, tz).date() - d0).days // days
        while k >= 0:
            t = at_time(d0 + datetime.timedelta(days=k * days), cfg['start'], tz)
            if t <= now:
                return t
            k -= 1
        return None
    return a + ((now - a) // iv) * iv


def slot_after(cfg, s):
    tz = zone(cfg.get('tz'))
    iv = cfg['interval']
    if iv % 86400 == 0:
        return at_time(local_dt(s, tz).date() + datetime.timedelta(days=iv // 86400), cfg['start'], tz)
    return s + iv


def next_run(cfg, now):
    """When the next check will happen (epoch), or None if disabled."""
    if not cfg.get('enabled'):
        return None
    a, iv, last = cfg['anchor'], cfg['interval'], cfg.get('last_slot')
    if now < a:
        return a
    s = slot_at_or_before(cfg, now)
    if last is None or s > last:
        return s          # due right now; the scheduler picks it up within 10 s
    return slot_after(cfg, s)


# ---------------- panel client ----------------
class Panel:
    def __init__(self):
        self.token = None

    def login(self):
        with open(CREDS) as f:
            c = json.load(f)
        r = self._raw('POST', '/login', {'username': c['username'], 'password': c['password']}, auth=False)
        self.token = r.get('token')
        if not self.token:
            raise RuntimeError('auto-updater could not log in to the panel')

    def _raw(self, method, path, body=None, auth=True, timeout=60, token=None):
        data = json.dumps(body).encode() if body is not None else None
        h = {'Content-Type': 'application/json'} if body is not None else {}
        t = token or (self.token if auth else None)
        if t:
            h['Authorization'] = 'Bearer ' + t
        req = urllib.request.Request(PANEL + path, data=data, headers=h, method=method)
        try:
            with urllib.request.urlopen(req, timeout=timeout) as r:
                txt = r.read().decode('utf-8', 'replace')
        except urllib.error.HTTPError as e:
            txt = e.read().decode('utf-8', 'replace')
            try:
                j = json.loads(txt)
            except ValueError:
                j = {}
            err = RuntimeError(j.get('error') or j.get('message') or ('HTTP %d' % e.code))
            err.code = e.code
            raise err
        try:
            return json.loads(txt) if txt.strip() else {}
        except ValueError:
            return {'raw': txt}

    def call(self, method, path, body=None, timeout=60):
        if not self.token:
            self.login()
        try:
            return self._raw(method, path, body, timeout=timeout)
        except RuntimeError as e:
            if getattr(e, 'code', 0) == 401:
                self.login()
                return self._raw(method, path, body, timeout=timeout)
            raise


panel = Panel()


def server_entry(sid):
    for s in panel.call('GET', '/servers'):
        if s.get('id') == sid:
            return s
    return None


def wait_status(sid, want_running, timeout):
    end = time.time() + timeout
    while time.time() < end:
        s = server_entry(sid)
        if s is None:
            return False
        if (s.get('status') == 'Running') == want_running:
            return True
        time.sleep(3)
    return False


def fix_server_pack(sid):
    """Server packs ship variables.txt defaults that fight the panel; re-apply our fixes."""
    try:
        with open(SERVERS_JSON) as f:
            entry = next((s for s in json.load(f) if s.get('id') == sid), None)
        d = (entry or {}).get('directory') or './servers/' + sid
        path = os.path.normpath(os.path.join('/opt/mc-web-manager', d, 'variables.txt'))
        if not path.startswith(SERVERS_DIR + '/') or not os.path.isfile(path):
            return False
        with open(path) as f:
            txt = f.read()
        new = re.sub(r'(?m)^RESTART=.*$', 'RESTART=false', txt)
        new = re.sub(r'(?m)^WAIT_FOR_USER_INPUT=.*$', 'WAIT_FOR_USER_INPUT=false', new)
        new = re.sub(r'(?m)^(JAVA_ARGS="[^"\n]*?)-Xms[0-9]+[KkMmGgTt]?\b', r'\1-Xms1G', new)
        new = re.sub(r'(?m)^(JAVA_ARGS="[^"\n]*)$', r'\1"', new)  # repair a missing closing quote
        if new != txt:
            with open(path, 'w') as f:
                f.write(new)
            return True
    except Exception:
        traceback.print_exc()
    return False


# ---------------- the job ----------------
# ---- an update replaces the server folder, including its backups/ folder. Park the
# backup zips (hard links: instant, no extra space) and put them back afterwards.
SAFE_DIR = os.path.join(SERVERS_DIR, '.msm-kept-backups')


def park_backups(sid):
    src = os.path.join(_sdir(sid), 'backups')
    dst = os.path.join(SAFE_DIR, sid)
    os.makedirs(dst, exist_ok=True)
    n = 0
    try:
        for e in os.scandir(src):
            if e.is_file() and not os.path.exists(os.path.join(dst, e.name)):
                os.link(e.path, os.path.join(dst, e.name)); n += 1
    except FileNotFoundError:
        pass
    return n


def restore_backups(sid):
    src = os.path.join(SAFE_DIR, sid)
    dst = os.path.join(_sdir(sid), 'backups')
    if not os.path.isdir(src):
        return 0
    os.makedirs(dst, exist_ok=True)
    n = 0
    for e in os.scandir(src):
        t = os.path.join(dst, e.name)
        if not os.path.exists(t):
            os.link(e.path, t); n += 1
        os.unlink(e.path)
    try:
        os.rmdir(src)
    except OSError:
        pass
    return n


def run_job(sid, reason, check_only=False):
    with lock:
        if sid in running:
            return
        running.add(sid)
        cfg = dict(state['servers'].get(sid, {}))
    installed = False
    try:
        set_status(sid, 'Checking for updates…')
        chk = panel.call('GET', '/servers/%s/update/check' % sid)
        cur = chk.get('current_version') or 'current'
        cur = re.sub(r'^curseforge-', '', cur).replace('.zip', '')
        latest = (chk.get('latest_file_name') or '').replace('.zip', '')
        if not chk.get('has_update'):
            add_history(sid, 'info', 'Checked · up to date (%s)' % cur)
            return
        if check_only or cfg.get('mode') != 'install':
            add_history(sid, 'update', 'Update available: %s → %s' % (cur, latest))
            return

        s = server_entry(sid)
        was_running = bool(s and s.get('status') == 'Running')
        players = 0
        if was_running:
            try:
                players = int(panel.call('GET', '/servers/%s/stats' % sid).get('players') or 0)
            except Exception:
                players = 0
        if players and cfg.get('skip_if_players', True):
            add_history(sid, 'skip', 'Skipped · %d player%s online · %s waiting' % (players, '' if players == 1 else 's', latest))
            return
        if players and cfg.get('warn', True):
            mins = max(1, min(60, int(cfg.get('warn_minutes', 5))))
            set_status(sid, 'Warning players (%d min)…' % mins)
            panel.call('POST', '/servers/%s/cmd' % sid, {'cmd': 'say [Auto-update] Server restarts in %d minute%s to update the modpack.' % (mins, '' if mins == 1 else 's')})
            time.sleep(max(0, mins * 60 - 30))
            panel.call('POST', '/servers/%s/cmd' % sid, {'cmd': 'say [Auto-update] Restarting in 30 seconds.'})
            time.sleep(30)

        backed = False
        if cfg.get('backup', True):
            set_status(sid, 'Backing up…')
            labelled_backup(sid, ('Before update to %s' % latest)[:60])
            backed = True

        if was_running:
            set_status(sid, 'Stopping server…')
            panel.call('POST', '/servers/%s/stop' % sid, timeout=120)
            if not wait_status(sid, False, 240):
                add_history(sid, 'error', 'Update aborted · server did not stop')
                return

        set_status(sid, 'Installing %s…' % latest)
        try:
            park_backups(sid)
            try:
                panel.call('POST', '/servers/%s/update/perform' % sid, timeout=3600)
            finally:
                restore_backups(sid)
        except Exception as e:
            add_history(sid, 'error', 'Update to %s failed: %s%s' % (latest, e, ' · backup made' if backed else ''))
            if was_running and cfg.get('restart_after', True):
                try:
                    panel.call('POST', '/servers/%s/start' % sid)
                except Exception:
                    pass
            return
        fixed = fix_server_pack(sid)

        restarted = ''
        if was_running and cfg.get('restart_after', True):
            set_status(sid, 'Starting server…')
            time.sleep(6)  # let the .sh helper mark new scripts executable
            panel.call('POST', '/servers/%s/start' % sid)
            restarted = ' · restarted'
        installed = True
        add_history(sid, 'ok', 'Updated %s → %s%s%s%s' % (cur, latest, ' · backup made' if backed else '', ' · launch settings fixed' if fixed else '', restarted))
    except Exception as e:
        traceback.print_exc()
        add_history(sid, 'error', 'Failed: %s' % e)
    finally:
        with lock:
            running.discard(sid)
        set_status(sid, '')
        # only after a real install - a plain "check for updates" must not
        # trigger a cache clear
        if installed:
            cache_after('after modpack update', sid)


def run_version(sid, file_id, label):
    """Install one specific modpack version (upgrade or downgrade) chosen in the Update tab."""
    with lock:
        if sid in running:
            return
        running.add(sid)
        state['servers'].setdefault(sid, {})['job'] = {'type': 'version', 'label': label, 'started': int(time.time())}
        save_state(state)
    installed = False
    try:
        s = server_entry(sid)
        was_running = bool(s and s.get('status') == 'Running')
        set_status(sid, 'Backing up\u2026')
        labelled_backup(sid, ('Before installing %s' % label)[:60])
        if was_running:
            set_status(sid, 'Stopping server\u2026')
            panel.call('POST', '/servers/%s/stop' % sid, timeout=120)
            if not wait_status(sid, False, 240):
                add_history(sid, 'error', 'Install of %s aborted \u00b7 server did not stop \u00b7 backup made' % label)
                return
        set_status(sid, 'Downloading and installing %s\u2026' % label)
        try:
            park_backups(sid)
            try:
                panel.call('POST', '/servers/%s/update/install/%d' % (sid, file_id), timeout=3600)
            finally:
                restore_backups(sid)
        except Exception as e:
            add_history(sid, 'error', 'Install of %s failed: %s \u00b7 backup made' % (label, e))
            if was_running:
                try:
                    panel.call('POST', '/servers/%s/start' % sid)
                except Exception:
                    pass
            return
        fixed = fix_server_pack(sid)
        if was_running:
            set_status(sid, 'Starting server\u2026')
            time.sleep(6)
            panel.call('POST', '/servers/%s/start' % sid)
        installed = True
        add_history(sid, 'ok', 'Installed %s (chosen by hand) \u00b7 backup made%s%s' % (label, ' \u00b7 launch settings fixed' if fixed else '', ' \u00b7 restarted' if was_running else ''))
    except Exception as e:
        traceback.print_exc()
        add_history(sid, 'error', 'Install of %s failed: %s' % (label, e))
    finally:
        with lock:
            running.discard(sid)
            st_ = state['servers'].get(sid, {})
            if st_.get('job'):
                st_['job']['finished'] = int(time.time())
            save_state(state)
        set_status(sid, '')
        # only after a real install - a plain "check for updates" must not
        # trigger a cache clear
        if installed:
            cache_after('after modpack update', sid)


def scheduler():
    while True:
        try:
            now = int(time.time())
            with lock:
                items = [(k, dict(v)) for k, v in state['servers'].items() if v.get('enabled')]
            for sid, cfg in items:
                s = slot_at_or_before(cfg, now)
                if s is None or s == cfg.get('last_slot') or (cfg.get('last_slot') or 0) > s:
                    continue
                with lock:
                    state['servers'][sid]['last_slot'] = s
                    save_state(state)
                if now - s > CATCH_UP:
                    add_history(sid, 'skip', 'Missed %s (server was off) · waiting for next time' % time.strftime('%a %H:%M', time.localtime(s)))
                    continue
                threading.Thread(target=run_job, args=(sid, 'schedule'), daemon=True).start()
        except Exception:
            traceback.print_exc()
        time.sleep(10)


# ---------------- HTTP API ----------------
DEFAULTS = {'enabled': False, 'interval': 86400, 'start': '04:00', 'mode': 'install', 'backup': True,
            'warn': True, 'warn_minutes': 5, 'skip_if_players': True, 'restart_after': True}


def public(sid):
    now = int(time.time())
    with lock:
        cfg = dict(DEFAULTS, **state['servers'].get(sid, {}))
    nr = next_run(cfg, now) if cfg.get('anchor') else None
    return {'server': sid, 'config': dict({k: cfg[k] for k in DEFAULTS}, tz=cfg.get('tz') or ''), 'next_run': nr, 'now': now,
            'tz': time.strftime('%Z'), 'utc_offset_min': int(-time.timezone / 60 if not time.localtime().tm_isdst else -time.altzone / 60),
            'running': sid in running, 'status': cfg.get('status') or '', 'history': cfg.get('history', []),
            'job': cfg.get('job')}


# ---- CPU per server, as a share of the whole machine (the panel reports one core = 100% and caps there)
CORES = os.cpu_count() or 1
HZ = os.sysconf('SC_CLK_TCK')
cpu_now = {}          # sid -> percent of total CPU


def _proc_table():
    kids, ticks = {}, {}
    for d in os.listdir('/proc'):
        if not d.isdigit():
            continue
        try:
            with open('/proc/%s/stat' % d) as fh:
                s = fh.read()
        except OSError:
            continue
        rest = s[s.rfind(')') + 2:].split()
        pid, ppid = int(d), int(rest[1])
        kids.setdefault(ppid, []).append(pid)
        ticks[pid] = int(rest[11]) + int(rest[12])
    return kids, ticks


cpu_wanted = [0.0]   # last time someone asked for CPU numbers; sample only while someone is looking


def cpu_sampler():
    prev, prev_t = {}, None
    while True:
        if time.time() - cpu_wanted[0] > 90:
            prev, prev_t = {}, None
            cpu_now.clear()
            time.sleep(3)
            continue
        try:
            kids, ticks = _proc_table()
            now = time.monotonic()
            cur = {}
            for sid in os.listdir(SERVERS_DIR):
                if not ID_RE.match(sid):
                    continue
                try:
                    with open(os.path.join(SERVERS_DIR, sid, 'server.pid')) as fh:
                        root = int(fh.read().strip())
                except (OSError, ValueError):
                    continue
                if root not in ticks:
                    continue
                tot, todo = 0, [root]
                while todo:
                    q = todo.pop()
                    tot += ticks.get(q, 0)
                    todo.extend(kids.get(q, []))
                cur[sid] = (root, tot)
            out = {}
            if prev_t is not None:
                dt = now - prev_t
                for sid, (root, tot) in cur.items():
                    if sid in prev and prev[sid][0] == root and dt > 0:
                        out[sid] = round(max(0.0, (tot - prev[sid][1]) / HZ / dt / CORES * 100), 1)
            cpu_now.clear(); cpu_now.update(out)
            prev, prev_t = cur, now
        except Exception:
            log('cpu sampler: ' + traceback.format_exc().splitlines()[-1])
        time.sleep(3)



# ---- server.properties + modpack memory (variables.txt) for the config page
PROP_KEYS = {
    'max-players': ('int', 1, 1000), 'view-distance': ('int', 2, 32), 'simulation-distance': ('int', 2, 32),
    'difficulty': ('enum', ('peaceful', 'easy', 'normal', 'hard')),
    'gamemode': ('enum', ('survival', 'creative', 'adventure', 'spectator')),
    'motd': ('str', 200), 'white-list': ('bool',), 'pvp': ('bool',),
}


def _sdir(sid):
    d = os.path.realpath(os.path.join(SERVERS_DIR, sid))
    if not d.startswith(os.path.realpath(SERVERS_DIR) + os.sep):
        raise ValueError('bad server')
    return d


def _prop_unescape(v):
    out, i = [], 0
    while i < len(v):
        c = v[i]
        if c == '\\' and i + 1 < len(v):
            n = v[i + 1]
            if n == 'u' and i + 6 <= len(v):
                try:
                    out.append(chr(int(v[i + 2:i + 6], 16))); i += 6; continue
                except ValueError:
                    pass
            out.append({'n': '\n', 't': '\t', 'r': '\r'}.get(n, n)); i += 2; continue
        out.append(c); i += 1
    return ''.join(out)


def _prop_escape(v):
    s = []
    for c in v:
        if c == '\\':
            s.append('\\\\')
        elif c in '\n\r':
            s.append(' ')
        elif ord(c) > 126 or ord(c) < 32:
            s.append('\\u%04x' % ord(c) if ord(c) < 0x10000 else '?')
        else:
            s.append(c)
    return ''.join(s)


def _mem_info():
    tot = avail = 0
    with open('/proc/meminfo') as fh:
        for line in fh:
            k, v = line.split(':', 1)
            if k == 'MemTotal':
                tot = int(v.split()[0])
            elif k == 'MemAvailable':
                avail = int(v.split()[0])
    return round(tot / 1048576, 1), round(avail / 1048576, 1)


XMX_RE = re.compile(r'-Xmx(\d+)([GgMm])')


def read_props(sid):
    d = _sdir(sid)
    props = {}
    try:
        with open(os.path.join(d, 'server.properties'), encoding='latin-1') as fh:
            for line in fh:
                line = line.rstrip('\r\n')
                if not line or line.lstrip().startswith(('#', '!')) or '=' not in line:
                    continue
                k, v = line.split('=', 1)
                k = k.strip()
                if k in PROP_KEYS:
                    props[k] = _prop_unescape(v)
    except OSError:
        pass
    mem = None
    vt = os.path.join(d, 'variables.txt')
    if os.path.exists(vt):
        with open(vt) as fh:
            m = re.search(r'(?m)^JAVA_ARGS="[^"\n]*', fh.read())
        x = m and XMX_RE.search(m.group(0))
        if x:
            n = int(x.group(1))
            mem = n if x.group(2) in 'Gg' else round(n / 1024, 1)
    tot, avail = _mem_info()
    return {'props': props, 'has_properties': os.path.exists(os.path.join(d, 'server.properties')),
            'pack_memory_gb': mem, 'machine': {'total_gb': tot, 'available_gb': avail}}


def write_props(sid, body):
    d = _sdir(sid)
    clean = {}
    for k, v in (body.get('props') or {}).items():
        spec = PROP_KEYS.get(k)
        if not spec:
            continue
        if spec[0] == 'int':
            n = int(v)
            if not spec[1] <= n <= spec[2]:
                raise ValueError('%s must be %d–%d' % (k, spec[1], spec[2]))
            clean[k] = str(n)
        elif spec[0] == 'enum':
            if v not in spec[1]:
                raise ValueError('bad %s' % k)
            clean[k] = v
        elif spec[0] == 'bool':
            clean[k] = 'true' if v in (True, 'true') else 'false'
        else:
            clean[k] = _prop_escape(str(v))[:spec[1] * 6]
    path = os.path.join(d, 'server.properties')
    if clean and os.path.exists(path):
        with open(path, encoding='latin-1') as fh:
            lines = fh.read().split('\n')
        seen = set()
        for i, line in enumerate(lines):
            if '=' in line and not line.lstrip().startswith(('#', '!')):
                k = line.split('=', 1)[0].strip()
                if k in clean:
                    lines[i] = k + '=' + clean[k]; seen.add(k)
        extra = [k + '=' + v for k, v in clean.items() if k not in seen]
        if extra:
            if lines and lines[-1] == '':
                lines = lines[:-1] + extra + ['']
            else:
                lines += extra
        tmp = path + '.msm-tmp'
        with open(tmp, 'w', encoding='latin-1') as fh:
            fh.write('\n'.join(lines))
        os.replace(tmp, path)
    mem = body.get('memory_gb')
    vt = os.path.join(d, 'variables.txt')
    if mem is not None and os.path.exists(vt):
        g = int(mem)
        tot, _ = _mem_info()
        if not 1 <= g <= max(1, int(tot)):
            raise ValueError('Memory must be 1–%d GB' % int(tot))
        with open(vt) as fh:
            txt = fh.read()
        def fix(m):
            line = m.group(0)
            if XMX_RE.search(line):
                line = XMX_RE.sub('-Xmx%dG' % g, line, count=1)
            else:
                line = line[:len('JAVA_ARGS="')] + '-Xmx%dG ' % g + line[len('JAVA_ARGS="'):]
            ms = re.search(r'-Xms(\d+)([GgMm])', line)
            if ms and (int(ms.group(1)) if ms.group(2) in 'Gg' else int(ms.group(1)) / 1024) > g:
                line = line.replace(ms.group(0), '-Xms%dG' % min(g, 1))
            return line
        new = re.sub(r'(?m)^JAVA_ARGS="[^"\n]*', fix, txt, count=1)
        if new != txt:
            tmp = vt + '.msm-tmp'
            with open(tmp, 'w') as fh:
                fh.write(new)
            os.chmod(tmp, os.stat(vt).st_mode & 0o777)
            os.replace(tmp, vt)
    return read_props(sid)



# ---- log limits: the panel only prunes when "Save" is pressed; re-apply each hour
def _logs_need_prune(sid, max_logs, days):
    d = os.path.join(_sdir(sid), 'logs')
    try:
        files = [e for e in os.scandir(d) if e.is_file() and e.name != 'latest.log']
    except OSError:
        return False
    if max_logs and len(files) > max_logs:
        return True
    if days:
        cut = time.time() - days * 86400
        return any(e.stat().st_mtime < cut for e in files)
    return False


def log_pruner():
    time.sleep(120)
    while True:
        try:
            for s in panel.call('GET', '/servers'):
                sid = s.get('id')
                if not sid or not ID_RE.match(sid):
                    continue
                try:
                    c = panel.call('GET', '/servers/%s/logs/config' % sid)
                    mx, days = int(c.get('max_logs') or 0), int(c.get('remove_old_logs') or 0)
                    if _logs_need_prune(sid, mx, days):
                        panel.call('POST', '/servers/%s/logs/config' % sid, {'max_logs': mx, 'remove_old_logs': days})
                        log('%s logs: re-applied limits (max %d, older than %d days)' % (sid, mx, days))
                except Exception as e:
                    log('%s logs: %s' % (sid, e))
        except Exception as e:
            log('log pruner: %s' % e)
        time.sleep(3600)



# ---- Files tab: listing with sizes/dates, rename, zip download (all confined to the server folder)
def _inside(sid, rel):
    base = _sdir(sid)
    rel = (rel or '').strip().strip('/')
    if '\x00' in rel:
        raise ValueError('bad path')
    full = os.path.realpath(os.path.join(base, rel))
    if full != base and not full.startswith(base + os.sep):
        raise ValueError('Path is outside the server folder')
    return base, full


def list_files(sid, rel):
    base, full = _inside(sid, rel)
    out = []
    with os.scandir(full) as it:
        for e in it:
            try:
                st = e.stat(follow_symlinks=False)
                d = e.is_dir(follow_symlinks=False)
                item = {'name': e.name, 'is_dir': d, 'mtime': int(st.st_mtime)}
                if d:
                    try:
                        with os.scandir(e.path) as it2:
                            n = 0
                            for _ in it2:
                                n += 1
                                if n >= 10000:
                                    break
                        item['count'] = n
                    except OSError:
                        item['count'] = None
                else:
                    item['size'] = st.st_size
                out.append(item)
            except OSError:
                continue
    return {'path': os.path.relpath(full, base) if full != base else '', 'files': out}


def rename_file(sid, src, dst_name):
    base, full = _inside(sid, src)
    if full == base:
        raise ValueError("Can't rename the server folder")
    if not dst_name or '/' in dst_name or dst_name in ('.', '..') or '\x00' in dst_name or len(dst_name) > 200:
        raise ValueError('Enter a name without slashes')
    target = os.path.join(os.path.dirname(full), dst_name)
    if os.path.lexists(target):
        raise ValueError('Something with that name already exists')
    os.rename(full, target)


def zip_files(sid, rels):
    base = _sdir(sid)
    buf = io.BytesIO()
    total = 0
    added = False
    with zipfile.ZipFile(buf, 'w', zipfile.ZIP_DEFLATED) as z:
        for rel in rels[:500]:
            _, full = _inside(sid, rel)
            if full == base:
                raise ValueError("Pick files or folders, not the whole server")
            parent = os.path.dirname(full)
            items = []
            if os.path.isdir(full) and not os.path.islink(full):
                for root, dirs, files in os.walk(full):
                    for fn in files:
                        items.append(os.path.join(root, fn))
            elif os.path.isfile(full):
                items.append(full)
            for fp in items:
                if os.path.islink(fp):
                    continue
                total += os.path.getsize(fp)
                if total > 1024 * 1024 * 1024:
                    raise ValueError('Selection is over 1 GB; download fewer files at a time')
                z.write(fp, os.path.relpath(fp, parent))
                added = True
    if not added:
        raise ValueError('Nothing found to download')
    return buf.getvalue()



# ---- Players tab: who is known / online / last seen, and fill missing IDs in the list files
JOIN_RE = re.compile(r'\]: (?:\[[^\]]*\] )?([A-Za-z0-9_.]{1,32}) (joined|left) the game\s*$')


def _jload(path, default):
    try:
        with open(path, encoding='utf-8') as fh:
            return json.load(fh)
    except (OSError, ValueError):
        return default


def players_info(sid):
    d = _sdir(sid)
    cache = _jload(os.path.join(d, 'usercache.json'), [])
    known = {}
    for e in cache if isinstance(cache, list) else []:
        n = e.get('name')
        if not n:
            continue
        last = None
        try:
            exp = datetime.datetime.strptime(e.get('expiresOn', ''), '%Y-%m-%d %H:%M:%S %z')
            y, mo = (exp.year, exp.month - 1) if exp.month > 1 else (exp.year - 1, 12)   # expiry = last login + 1 month
            import calendar
            last = int(exp.replace(year=y, month=mo, day=min(exp.day, calendar.monthrange(y, mo)[1])).timestamp())
        except ValueError:
            pass
        known[n.lower()] = {'name': n, 'uuid': e.get('uuid', ''), 'last_seen': last}
    online, joined = set(), {}
    try:
        with open(os.path.join(d, 'logs', 'latest.log'), encoding='utf-8', errors='replace') as fh:
            for line in fh:
                if 'the game' not in line:
                    continue
                m = JOIN_RE.search(line.rstrip('\n'))
                if not m:
                    continue
                n = m.group(1).lower()
                if m.group(2) == 'joined':
                    online.add(n)
                    t = re.match(r'^\[(?:\d{2}[A-Za-z]{3}\d{4} )?(\d{1,2}:\d{2})', line)
                    joined[n] = t.group(1) if t else ''
                else:
                    online.discard(n)
    except OSError:
        pass
    lists = {}
    for key, fn in (('ops', 'ops.json'), ('whitelist', 'whitelist.json'), ('banned_players', 'banned-players.json'), ('banned_ips', 'banned-ips.json')):
        v = _jload(os.path.join(d, fn), [])
        lists[key] = v if isinstance(v, list) else []
    return {'known': list(known.values()), 'online': sorted(online), 'joined_at': joined, 'lists': lists,
            'missing_ids': sum(1 for k in ('ops', 'whitelist', 'banned_players') for e in lists[k] if not e.get('uuid'))}


def fix_player_ids(sid):
    """Fill empty "uuid" fields in ops/whitelist/banned-players from usercache.json. Only safe while stopped."""
    d = _sdir(sid)
    cache = _jload(os.path.join(d, 'usercache.json'), [])
    ids = {e.get('name', '').lower(): e.get('uuid') for e in (cache if isinstance(cache, list) else []) if e.get('uuid')}
    fixed, unknown = 0, []
    for fn in ('ops.json', 'whitelist.json', 'banned-players.json'):
        path = os.path.join(d, fn)
        lst = _jload(path, None)
        if not isinstance(lst, list):
            continue
        changed = False
        for e in lst:
            if isinstance(e, dict) and not e.get('uuid') and e.get('name'):
                u = ids.get(e['name'].lower())
                if u:
                    e['uuid'] = u; fixed += 1; changed = True
                else:
                    unknown.append(e['name'])
        if changed:
            tmp = path + '.msm-tmp'
            with open(tmp, 'w', encoding='utf-8') as fh:
                json.dump(lst, fh, indent=2)
            os.replace(tmp, path)
    return {'fixed': fixed, 'unknown': sorted(set(unknown))}



# ---- Settings page: test the CurseForge key the panel uses (key never leaves this machine except to CurseForge)
def test_cf_key():
    key = ''
    for path in ('/opt/mc-web-manager/api_key.txt', os.path.join(SERVERS_DIR, 'api_key.txt')):
        try:
            with open(path) as fh:
                key = fh.read().strip()
            if key:
                break
        except OSError:
            continue
    if not key:
        return {'ok': False, 'message': 'No key saved'}
    req = urllib.request.Request('https://api.curseforge.com/v1/games/432', headers={'x-api-key': key, 'Accept': 'application/json', 'User-Agent': 'msm-updater'})
    try:
        with urllib.request.urlopen(req, timeout=15) as r:
            d = json.load(r)
        return {'ok': True, 'message': 'Works · connected to CurseForge (%s)' % ((d.get('data') or {}).get('name') or 'Minecraft')}
    except urllib.error.HTTPError as e:
        return {'ok': False, 'message': {401: 'CurseForge rejected this key', 403: 'CurseForge rejected this key'}.get(e.code, 'CurseForge answered HTTP %d' % e.code)}
    except Exception as e:
        return {'ok': False, 'message': "Couldn't reach CurseForge: %s" % (getattr(e, 'reason', None) or e)}



# ---- Gatekeeper for account changes (nginx sends /settings/users* and /settings/profile/password here):
# enforce a minimum password length and keep the system account (used by this service) intact.
PW_MIN = 10
GATE_RE = re.compile(r'^/settings/(users(?:/([^/?]+)(/password|/role)?)?|profile/password)$')


def _system_user():
    try:
        with open(CREDS) as fh:
            return json.load(fh).get('username', '')
    except (OSError, ValueError):
        return ''


def gate_check(method, path, body):
    m = GATE_RE.match(path)
    if not m:
        return 'Not allowed'
    target = urllib.parse.unquote(m.group(2) or '')
    sub = m.group(3) or ''
    if target and target == _system_user() and (method == 'DELETE' or sub in ('/password', '/role')):
        return 'This is the system account that auto-updates and backups use, so it can\'t be changed here.'
    if method == 'POST':
        pw = None
        if path == '/settings/users':
            pw = body.get('password')
        elif sub == '/password':
            pw = body.get('password')
        elif path == '/settings/profile/password':
            pw = body.get('new_password')
        if pw is not None and len(str(pw)) < PW_MIN:
            return 'Passwords need at least %d characters.' % PW_MIN
    return None



# ---- Two-factor login (TOTP, RFC 6238). Secrets live in /var/lib/msm-updater/totp.json (0600).
import base64, hashlib, hmac as _hmac, secrets as _secrets, struct
TOTP_FILE = '/var/lib/msm-updater/totp.json'
totp_lock = threading.Lock()


def totp_load():
    try:
        with open(TOTP_FILE) as fh:
            d = json.load(fh)
            return d if isinstance(d, dict) else {}
    except (OSError, ValueError):
        return {}


def totp_save(d):
    tmp = TOTP_FILE + '.tmp'
    fd = os.open(tmp, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600)
    with os.fdopen(fd, 'w') as fh:
        json.dump(d, fh)
    os.replace(tmp, TOTP_FILE)


def totp_at(secret, counter):
    key = base64.b32decode(secret + '=' * (-len(secret) % 8))
    h = _hmac.new(key, struct.pack('>Q', counter), hashlib.sha1).digest()
    o = h[-1] & 15
    return '%06d' % ((struct.unpack('>I', h[o:o + 4])[0] & 0x7fffffff) % 1000000)


def totp_verify(entry, code, field='last'):
    """True if code matches now ±30 s and wasn't used before (no replays)."""
    code = re.sub(r'\s', '', str(code or ''))
    if not re.fullmatch(r'\d{6}', code) or not entry.get('secret'):
        return False
    now = int(time.time() // 30)
    for c in (now, now - 1, now + 1):
        if _hmac.compare_digest(totp_at(entry['secret'], c), code) and c > int(entry.get(field) or 0):
            entry[field] = c
            return True
    return False


def whoami(headers):
    """Profile of the caller (any role) from their Bearer token or mc_session cookie, else None."""
    auth = headers.get('Authorization', '')
    tok = auth[7:] if auth.startswith('Bearer ') else ''
    if tok in ('', 'cookie'):
        m = re.search(r'(?:^|;\s*)mc_session=([A-Za-z0-9_.\-]{10,200})', headers.get('Cookie', ''))
        tok = m.group(1) if m else ''
    if len(tok) < 10:
        return None
    try:
        p = panel._raw('GET', '/settings/profile', token=tok, timeout=10)
        return p if p.get('username') else None
    except Exception:
        return None



# ---- Servers list: real memory (variables.txt for modpacks) and when each server was last online
def servers_overview():
    out = {}
    for sid in os.listdir(SERVERS_DIR):
        if not ID_RE.match(sid) or sid.startswith('.'):
            continue
        d = os.path.join(SERVERS_DIR, sid)
        if not os.path.isdir(d):
            continue
        item = {'memory_gb': None, 'last_online': None, 'loader': None, 'mc_version': None, 'max_players': None, 'last_backup': None}
        vt = os.path.join(d, 'variables.txt')
        try:
            with open(vt) as fh:
                vtxt = fh.read()
            for key, field in (('MODLOADER', 'loader'), ('MINECRAFT_VERSION', 'mc_version')):
                mm = re.search(r'(?m)^%s=["\']?([^"\'\n]{1,40})' % key, vtxt)
                if mm:
                    item[field] = mm.group(1).strip()
            m = re.search(r'(?m)^JAVA_ARGS="[^"\n]*', vtxt)
            x = m and XMX_RE.search(m.group(0))
            if x:
                n = int(x.group(1))
                item['memory_gb'] = n if x.group(2) in 'Gg' else round(n / 1024, 1)
        except OSError:
            pass
        try:
            item['last_online'] = int(os.stat(os.path.join(d, 'logs', 'latest.log')).st_mtime)
        except OSError:
            pass
        try:
            with open(os.path.join(d, 'server.properties'), encoding='latin-1') as fh:
                mm = re.search(r'(?m)^max-players=(\d{1,5})', fh.read())
            item['max_players'] = int(mm.group(1)) if mm else None
        except OSError:
            pass
        try:
            zips = [e.stat().st_mtime for e in os.scandir(os.path.join(d, 'backups')) if e.name.endswith('.zip')]
            item['last_backup'] = int(max(zips)) if zips else None
        except OSError:
            pass
        out[sid] = item
    return out



# ---- Leftover-process cleanup. The panel's Stop (after its 60 s timeout) and modpack updates
# can kill only the start script and leave Minecraft's Java running. If the panel says a server
# is Stopped / gone (or stuck in Stopping), or its folder was replaced, but a Java process is
# still running in that server's folder, stop it: SIGTERM (Minecraft saves and exits), SIGKILL later.
import signal
REAP_GRACE = {'Stopped': 60, 'gone': 60, 'deleted-folder': 60, 'Stopping': 180}
_reap_seen = {}    # pid -> (reason, first_seen)
_reap_term = {}    # pid -> time SIGTERM was sent


def _java_procs():
    me = os.getuid()
    base = os.path.realpath(SERVERS_DIR) + os.sep
    out = []
    for d in os.listdir('/proc'):
        if not d.isdigit():
            continue
        try:
            st = os.stat('/proc/' + d)
            if st.st_uid != me:
                continue
            with open('/proc/%s/comm' % d) as fh:
                if fh.read().strip() != 'java':
                    continue
            cwd = os.readlink('/proc/%s/cwd' % d)
        except OSError:
            continue
        deleted = cwd.endswith(' (deleted)')
        path = cwd[:-10] if deleted else cwd
        if not (path + os.sep).startswith(base):
            continue
        sid = path[len(base):].split(os.sep)[0]
        out.append((int(d), sid, deleted))
    return out


def reaper():
    time.sleep(90)
    while True:
        try:
            procs = _java_procs()
            if procs:
                status = {s.get('id'): s.get('status') for s in panel.call('GET', '/servers')}
                now = time.time()
                alive = set()
                for pid, sid, deleted in procs:
                    alive.add(pid)
                    st = status.get(sid)
                    reason = 'deleted-folder' if deleted else ('gone' if st is None else (st if st in ('Stopped', 'Stopping') else None))
                    if not reason:
                        _reap_seen.pop(pid, None)
                        continue
                    first = _reap_seen.setdefault(pid, (reason, now))[1]
                    if now - first < REAP_GRACE[reason]:
                        continue
                    if pid not in _reap_term:
                        os.kill(pid, signal.SIGTERM)
                        _reap_term[pid] = now
                        log('cleanup: %s Java (pid %d) still running while panel says %s; asked it to stop' % (sid, pid, reason))
                    elif now - _reap_term[pid] > 60:
                        os.kill(pid, signal.SIGKILL)
                        log('cleanup: %s Java (pid %d) ignored the stop request; force-stopped it' % (sid, pid))
                for d in (_reap_seen, _reap_term):
                    for pid in [p for p in d if p not in alive]:
                        d.pop(pid, None)
            else:
                _reap_seen.clear(); _reap_term.clear()
        except Exception as e:
            log('cleanup: %s' % e)
        time.sleep(30)



# ---- Ports: the panel creates every server on 25565. When a NEW server shows up on a port another
# server already uses, move it to the next free port (existing servers are never changed).
CFG_KEYS = ('name', 'log_location', 'autostart_delay', 'server_ip', 'memory', 'shutdown_timeout', 'remove_old_logs',
            'auto_start', 'crash_detection', 'auto_update', 'directory', 'java_override', 'execution_command', 'stop_command')


def _listening_ports():
    ports = set()
    for fn in ('/proc/net/tcp', '/proc/net/tcp6'):
        try:
            with open(fn) as fh:
                next(fh)
                for line in fh:
                    parts = line.split()
                    if parts[3] == '0A':   # LISTEN
                        ports.add(int(parts[1].rsplit(':', 1)[1], 16))
        except OSError:
            pass
    return ports


def port_keeper():
    time.sleep(60)
    while True:
        try:
            servers = panel.call('GET', '/servers')
            ids = [s.get('id') for s in servers if s.get('id')]
            with lock:
                known = state.get('known_servers')
                if known is None:                       # first run: remember what exists, change nothing
                    state['known_servers'] = ids
                    save_state(state)
                    known = ids
            new = [s for s in servers if s.get('id') and s['id'] not in known]
            for s in new:
                sid = s['id']
                others = {str(o.get('server_port') or '25565') for o in servers if o.get('id') != sid}
                port = str(s.get('server_port') or '25565')
                if port in others:
                    used = {int(p) for p in others if str(p).isdigit()} | _listening_ports()
                    n = 25566
                    while n in used or n in (8081, 8090):
                        n += 1
                    full = panel.call('GET', '/servers/%s' % sid)
                    body = {k: full.get(k) for k in CFG_KEYS if k in full}
                    body['server_port'] = str(n)
                    panel.call('POST', '/servers/%s/config' % sid, body)
                    log('ports: new server %s was on %s like another server; moved it to %d' % (sid, port, n))
                    add_history(sid, 'ok', 'Port set to %d (25565 was taken by another server)' % n)
                with lock:
                    state.setdefault('known_servers', []).append(sid)
                    save_state(state)
            with lock:   # forget deleted servers
                state['known_servers'] = [i for i in state.get('known_servers', []) if i in ids]
                save_state(state)
        except Exception as e:
            log('ports: %s' % e)
        time.sleep(20)



# ---- .sh permission fixer (was the separate msm-sh-exec service). Modpack server packs ship
# start.sh etc. without the executable bit; the panel's "./start.sh" then fails. Only the server
# folder and one level below are checked (that's where these scripts live), every 5 s.
def sh_fixer():
    while True:
        try:
            for sid in os.listdir(SERVERS_DIR):
                d = os.path.join(SERVERS_DIR, sid)
                if sid.startswith('.') or not os.path.isdir(d):
                    continue
                dirs = [d] + [e.path for e in os.scandir(d) if e.is_dir(follow_symlinks=False) and e.name not in ('world', 'mods', 'libraries', 'config', 'logs', 'backups', 'crash-reports')]
                for folder in dirs:
                    try:
                        for e in os.scandir(folder):
                            if e.name.endswith('.sh') and e.is_file(follow_symlinks=False):
                                mode = e.stat(follow_symlinks=False).st_mode
                                if not mode & 0o100:
                                    os.chmod(e.path, mode | 0o110)
                                    log('made executable: %s' % os.path.relpath(e.path, SERVERS_DIR))
                    except OSError:
                        pass
        except Exception as e:
            log('sh fixer: %s' % e)
        time.sleep(5)


_auth_cache = {}

# ---- Cache cleaner: Linux keeps recently read/written files in memory (page cache). That memory is
# released on demand anyway, but on a VM the host counts it as used. Optionally drop only the panel's
# own files (server folders, backups, panel update backups) from the cache: never other programs' files.
import subprocess
CACHE_DEFAULTS = {'enabled': False, 'every_hours': 6, 'on_stop': True, 'running': False, 'after_events': True}
PANEL_DIR = '/opt/mc-web-manager'
UPDATES_DIR = PANEL_DIR + '/updates'
PANEL_BIN = PANEL_DIR + '/mc-web-manager'


def cache_cfg():
    c = dict(CACHE_DEFAULTS)
    c.update(state.get('cache') or {})
    return c


def _files_under(top):
    out, stack = [], [top]
    while stack:
        d = stack.pop()
        try:
            with os.scandir(d) as it:
                for e in it:
                    try:
                        if e.is_symlink():
                            continue
                        if e.is_dir(follow_symlinks=False):
                            stack.append(e.path)
                        elif e.is_file(follow_symlinks=False):
                            out.append(e.path)
                    except OSError:
                        pass
        except OSError:
            pass
    return out


def _cached_bytes(files):
    total = 0
    for i in range(0, len(files), 400):
        try:
            r = subprocess.run(['fincore', '-b', '-n', '-o', 'RES', '--'] + files[i:i + 400],
                               capture_output=True, text=True, timeout=60)
            total += sum(int(x) for x in r.stdout.split() if x.isdigit())
        except (OSError, subprocess.SubprocessError, ValueError):
            pass
    return total


def _evict(files):
    flags = os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK | getattr(os, 'O_NOATIME', 0)
    for p in files:
        try:
            fd = os.open(p, flags)
        except OSError:
            try:
                fd = os.open(p, flags & ~getattr(os, 'O_NOATIME', 0))
            except OSError:
                continue
        try:
            os.posix_fadvise(fd, 0, 0, os.POSIX_FADV_DONTNEED)
        except OSError:
            pass
        finally:
            os.close(fd)


def _cache_targets(only_sid=None, include_running=False):
    """Folders to clear: only files written once and rarely read again.

    A server's mods, libraries, configs and world are what Minecraft reads on
    every start; clearing them made starts crawl on slow disks, so they are
    never cleared. Per server only backups/, crash-reports/ and logs/ are.
    include_running is kept for API compatibility and no longer matters.
    """
    dirs = []
    try:
        names = os.listdir(SERVERS_DIR)
    except OSError:
        names = []
    for sid in names:
        if not ID_RE.match(sid) or (only_sid and sid != only_sid):
            continue
        p = os.path.join(SERVERS_DIR, sid)
        if not os.path.isdir(p) or os.path.islink(p):
            continue
        for sub in ('backups', 'crash-reports', 'logs'):
            q = os.path.join(p, sub)
            if os.path.isdir(q) and not os.path.islink(q):
                dirs.append(q)
    if not only_sid:
        dirs += _panel_paths()
    return dirs


def _panel_paths():
    """The panel's own files outside servers/: binary, old binaries, update downloads, uploads, backups, logs."""
    out = []
    try:
        for e in os.scandir(PANEL_DIR):
            # the running panel program itself is needed, leave it cached
            if e.name not in ('servers', 'mc-web-manager') and not e.is_symlink():
                out.append(e.path)
    except OSError:
        pass
    return out


cache_busy = threading.Lock()


def cache_after(reason, sid=None, delay=60):
    """Free cache a little after an update/backup/install finished (if the user turned that on)."""
    c = cache_cfg()
    if not (c['enabled'] and c['after_events']):
        return
    def go():
        time.sleep(delay)
        clear_cache(reason, only_sid=sid)
    threading.Thread(target=go, daemon=True).start()


def clear_cache(reason, only_sid=None, include_running=None, paths=None):
    if include_running is None:
        include_running = cache_cfg()['running']
    if not cache_busy.acquire(blocking=False):
        return None
    try:
        files = []
        for d in (paths if paths is not None else _cache_targets(only_sid, include_running)):
            if os.path.isdir(d) and not os.path.islink(d):
                files += _files_under(d)
            elif os.path.isfile(d) and not os.path.islink(d):
                files.append(d)
        before = _cached_bytes(files)
        _evict(files)
        after = _cached_bytes(files)
        freed = max(0, before - after)
        with lock:
            c = state.setdefault('cache', {})
            c['last_run'] = int(time.time())
            c['last_freed'] = freed
            c['last_reason'] = reason
            save_state(state)
        log('cache: freed %d MB (%s%s)' % (freed // 1048576, reason, ', ' + only_sid if only_sid else ''))
        return freed
    finally:
        cache_busy.release()


def cache_status():
    c = cache_cfg()
    # what the cleaner may free (backups, logs, update files) ...
    files = []
    for d in _cache_targets():
        files += _files_under(d) if os.path.isdir(d) else [d]
    # ... and what it always keeps: the files servers read to run
    clearable = set(files)
    game = [f for f in _files_under(SERVERS_DIR) if f not in clearable]
    mi = {}
    try:
        with open('/proc/meminfo') as fh:
            for line in fh:
                k, v = line.split(':', 1)
                mi[k] = int(v.split()[0]) * 1024
    except (OSError, ValueError):
        pass
    return {'enabled': c['enabled'], 'every_hours': c['every_hours'], 'on_stop': c['on_stop'], 'running': c['running'],
            'after_events': c['after_events'],
            'last_run': c.get('last_run'), 'last_freed': c.get('last_freed'), 'last_reason': c.get('last_reason'),
            'panel_cached': _cached_bytes(files), 'game_cached': _cached_bytes(game), 'system_cached': mi.get('Cached', 0) + mi.get('Buffers', 0),
            'mem_total': mi.get('MemTotal', 0), 'mem_available': mi.get('MemAvailable', 0)}


def set_cache_cfg(body):
    new = {'enabled': bool(body.get('enabled')), 'on_stop': bool(body.get('on_stop', True)),
           'running': bool(body.get('running', False)), 'after_events': bool(body.get('after_events', True))}
    h = int(body.get('every_hours', 6))
    if h not in (0, 1, 3, 6, 12, 24):
        raise ValueError('every_hours must be 0, 1, 3, 6, 12 or 24')
    new['every_hours'] = h
    with lock:
        state.setdefault('cache', {}).update(new)
        save_state(state)


def _bin_id():
    try:
        st = os.stat(PANEL_BIN)
        return '%d:%d' % (st.st_ino, int(st.st_mtime))
    except OSError:
        return ''


def _new_backups(since, done):
    """Backup files (server backups, panel update downloads) written after `since` and untouched for 30 s."""
    out, now = [], time.time()
    try:
        names = os.listdir(SERVERS_DIR)
    except OSError:
        names = []
    dirs = [os.path.join(SERVERS_DIR, d, 'backups') for d in names if ID_RE.match(d)] + [PANEL_DIR + '/backups', UPDATES_DIR]
    for d in dirs:
        if not os.path.isdir(d) or os.path.islink(d):
            continue
        for p in _files_under(d):
            try:
                m = os.stat(p).st_mtime
            except OSError:
                continue
            if since - 5 <= m < now - 30 and (p, m) not in done:   # file times lag the clock slightly
                out.append((m, p))
    return out


def _tree_quiet(path, secs):
    """True when nothing in the top two levels of `path` changed for `secs` seconds (an install has finished)."""
    newest = 0
    try:
        for e in os.scandir(path):
            newest = max(newest, e.stat(follow_symlinks=False).st_mtime)
            if e.is_dir(follow_symlinks=False):
                for f in os.scandir(e.path):
                    newest = max(newest, f.stat(follow_symlinks=False).st_mtime)
    except OSError:
        return False
    return time.time() - newest > secs


_native = {'at': 0, 'yes': False}


def panel_native():
    """True once the panel (0.0.94+) runs the cache cleaner and server options
    itself. Checked at most every 5 minutes."""
    if time.time() - _native['at'] < 300:
        return _native['yes']
    _native['at'] = time.time()
    try:
        panel.call('GET', '/settings/cache', timeout=60)
        yes = True
    except Exception:
        yes = False
    if yes and not _native['yes']:
        migrate_to_panel()
    _native['yes'] = yes
    return yes


def migrate_to_panel():
    """Hand the cache settings and "stop when nobody plays" times to the panel once."""
    with lock:
        if state.get('migrated_native'):
            return
        c = dict(state.get('cache', {}))
        idle = dict(state.get('idle_stop', {}))
    try:
        body = {k: c[k] for k in ('enabled', 'every_hours', 'on_stop', 'after_events', 'last_run') if k in c}
        if body:
            panel.call('POST', '/settings/cache', body)
        for sid, n in idle.items():
            panel.call('POST', '/servers/%s/options' % sid, {'idle_minutes': n})
    except Exception as e:
        log('native: could not hand settings to the panel yet: %s' % e)
        _native['at'] = 0
        return
    with lock:
        state['migrated_native'] = True
        state.pop('idle_stop', None)
        save_state(state)
    log('native: the panel now runs the cache cleaner and server options (settings handed over)')


def cache_cleaner():
    time.sleep(60)
    prev = {}
    bin_seen, bk_since, known = _bin_id(), time.time(), None
    bk_done = set()
    fresh = {}       # newly created server id -> first seen
    while True:
        if panel_native():
            time.sleep(60)
            continue
        try:
            c = cache_cfg()
            if c['enabled']:
                cur = {s.get('id'): s.get('status') for s in panel.call('GET', '/servers')}
                if c['after_events']:
                    b = _bin_id()
                    if b and b != bin_seen:          # the panel updated itself (new binary, old one kept as backup)
                        bin_seen = b
                        clear_cache('after panel update', paths=_panel_paths())
                    nb = _new_backups(bk_since, bk_done)
                    if nb:
                        bk_done.update((p, m) for m, p in nb)
                        if len(bk_done) > 2000:
                            bk_done.clear()
                            bk_since = time.time() - 30
                        clear_cache('after backup', paths=[p for _, p in nb])
                    ids = {k for k in cur if k and ID_RE.match(k)}
                    if known is not None:
                        for k in ids - known:
                            fresh.setdefault(k, time.time())
                    known = ids
                    for k in list(fresh):
                        if k not in ids or time.time() - fresh[k] > 6 * 3600:
                            fresh.pop(k, None)
                        elif cur.get(k) in ('Stopped', 'Error') and _tree_quiet(os.path.join(SERVERS_DIR, k), 180):
                            fresh.pop(k, None)
                            clear_cache('after install', only_sid=k)
                else:
                    bin_seen, bk_since, known = _bin_id(), time.time(), None
                if c['on_stop']:
                    for sid, st in cur.items():
                        if st in ('Stopped', 'Error') and prev.get(sid) in ('Running', 'Stopping', 'Starting') and sid and ID_RE.match(sid):
                            time.sleep(5)   # let the last world save land on disk
                            clear_cache('server stopped', only_sid=sid)
                prev = cur
                every = c['every_hours'] * 3600
                if every and time.time() - (c.get('last_run') or 0) >= every:
                    clear_cache('every %d h' % c['every_hours'])
            else:
                prev = {}
        except Exception as e:
            log('cache: %s' % e)
        time.sleep(30)



# ---------------------------------------------------------------------------
# Per-server options: stop when nobody plays, recommended Java flags, memory
# ---------------------------------------------------------------------------

# Aikar's G1 flags (https://docs.papermc.io/paper/aikars-flags), minus
# -XX:+AlwaysPreTouch: that reserves the whole -Xmx at start, which on a
# machine where the limits are close to the total RAM does more harm than good.
AIKAR_BASE = ['-XX:+UseG1GC', '-XX:+ParallelRefProcEnabled', '-XX:MaxGCPauseMillis=200',
              '-XX:+UnlockExperimentalVMOptions', '-XX:+DisableExplicitGC', '-XX:G1ReservePercent=20',
              '-XX:G1HeapWastePercent=5', '-XX:G1MixedGCCountTarget=4', '-XX:InitiatingHeapOccupancyPercent=15',
              '-XX:G1MixedGCLiveThresholdPercent=90', '-XX:G1RSetUpdatingPauseTimePercent=5',
              '-XX:SurvivorRatio=32', '-XX:+PerfDisableSharedMem', '-XX:MaxTenuringThreshold=1']
AIKAR_SMALL = ['-XX:G1NewSizePercent=30', '-XX:G1MaxNewSizePercent=40', '-XX:G1HeapRegionSize=8M']
AIKAR_LARGE = ['-XX:G1NewSizePercent=40', '-XX:G1MaxNewSizePercent=50', '-XX:G1HeapRegionSize=16M']
OTHER_GC = ('-XX:+UseZGC', '-XX:+UseShenandoahGC', '-XX:+UseParallelGC', '-XX:+UseSerialGC')


def _flag_key(tok):
    t = tok.split('=', 1)[0]
    return t.replace('-XX:+', '-XX:').replace('-XX:-', '-XX:')


AIKAR_KEYS = {_flag_key(t) for t in AIKAR_BASE + AIKAR_SMALL + AIKAR_LARGE}


def _java_args(sid):
    """(path to variables.txt, full text, JAVA_ARGS tokens) or (None, None, None)."""
    vt = os.path.join(SERVERS_DIR, sid, 'variables.txt')
    try:
        with open(vt) as fh:
            txt = fh.read()
    except OSError:
        return None, None, None
    m = re.search(r'(?m)^JAVA_ARGS="([^"\n]*)"', txt)
    if not m:
        return None, None, None
    return vt, txt, m.group(1).split()


def jvm_flags_info(sid):
    vt, _, toks = _java_args(sid)
    if vt is None:
        return {'supported': False, 'enabled': False, 'conflict': None}
    have = {_flag_key(t) for t in toks}
    conflict = next((t for t in toks if t in OTHER_GC), None)
    return {'supported': True, 'conflict': conflict,
            'enabled': '-XX:G1HeapRegionSize' in have and '-XX:MaxGCPauseMillis' in have}


def jvm_flags_set(sid, enabled):
    vt, txt, toks = _java_args(sid)
    if vt is None:
        raise ValueError("This server has no JAVA_ARGS in variables.txt, so the flags can't be set here")
    if enabled and any(t in OTHER_GC for t in toks):
        raise ValueError('This server already uses a different garbage collector')
    keep = [t for t in toks if _flag_key(t) not in AIKAR_KEYS]
    if enabled:
        x = next((XMX_RE.search(t) for t in keep if XMX_RE.search(t)), None)
        gb = (int(x.group(1)) if x.group(2) in 'Gg' else int(x.group(1)) / 1024) if x else 4
        keep += AIKAR_BASE + (AIKAR_LARGE if gb >= 12 else AIKAR_SMALL)
    new = re.sub(r'(?m)^JAVA_ARGS="[^"\n]*"', lambda _m: 'JAVA_ARGS="%s"' % ' '.join(keep), txt, count=1)
    tmp = vt + '.msm-tmp'
    with open(tmp, 'w') as fh:
        fh.write(new)
    st = os.stat(vt)
    os.chmod(tmp, st.st_mode & 0o777)
    os.replace(tmp, vt)


def _mem_total_gb():
    try:
        with open('/proc/meminfo') as fh:
            for line in fh:
                if line.startswith('MemTotal:'):
                    return round(int(line.split()[1]) / 1048576, 1)
    except OSError:
        pass
    return None


def server_options(sid):
    with lock:
        idle = int(state.get('idle_stop', {}).get(sid, 0))
    ov = servers_overview()
    try:
        status = {s.get('id'): s.get('status') for s in panel.call('GET', '/servers')}
    except Exception:
        status = {}
    others = sum((ov.get(k, {}).get('memory_gb') or 0) for k, st in status.items()
                 if k != sid and st in ('Running', 'Starting'))
    return {'idle_minutes': idle, 'jvm': jvm_flags_info(sid),
            'memory_gb': ov.get(sid, {}).get('memory_gb'), 'mem_total_gb': _mem_total_gb(),
            'other_running_gb': others}


def set_server_options(sid, body):
    if 'idle_minutes' in body:
        n = int(body.get('idle_minutes') or 0)
        if n not in (0, 10, 15, 30, 60, 120, 240):
            raise ValueError('Choose off, 10, 15, 30, 60, 120 or 240 minutes')
        with lock:
            d = state.setdefault('idle_stop', {})
            if n:
                d[sid] = n
            else:
                d.pop(sid, None)
            save_state(state)
    if 'jvm_flags' in body:
        jvm_flags_set(sid, bool(body.get('jvm_flags')))


def idle_watcher():
    """Stop a server once nobody has been online for its idle time."""
    last_seen = {}
    while True:
        time.sleep(60)
        if panel_native():
            continue
        try:
            with lock:
                idle = dict(state.get('idle_stop', {}))
                busy = set(running)
            if not idle:
                last_seen.clear()
                continue
            now = time.time()
            for sid, minutes in idle.items():
                try:
                    s = panel.call('GET', '/servers/%s' % sid)
                except Exception:
                    continue
                if s.get('status') != 'Running':
                    last_seen.pop(sid, None)       # counts again from the next start
                    continue
                if (s.get('players') or 0) > 0 or sid in busy:
                    last_seen[sid] = now
                    continue
                since = last_seen.setdefault(sid, now)
                if now - since >= minutes * 60:
                    log('idle: stopping %s after %d min with nobody online' % (sid, minutes))
                    try:
                        panel.call('POST', '/servers/%s/stop' % sid)
                        add_history(sid, 'info', 'Stopped after %d min with nobody online' % minutes)
                    except Exception as e:
                        log('idle: could not stop %s: %s' % (sid, e))
                    last_seen.pop(sid, None)
        except Exception:
            traceback.print_exc()


class H(BaseHTTPRequestHandler):
    server_version = 'msm-updater'

    def log_message(self, *a):
        pass

    def send(self, code, obj):
        b = json.dumps(obj).encode()
        self.send_response(code)
        self.send_header('Content-Type', 'application/json')
        self.send_header('Cache-Control', 'no-store')
        self.send_header('Content-Length', str(len(b)))
        self.end_headers()
        self.wfile.write(b)

    def client_ip_header(self):
        """The browser's address as nginx saw it (X-Real-IP is set by nginx, never
        taken from the browser), passed on so the panel's activity log shows it."""
        ip = (self.headers.get('X-Real-IP') or '').strip()
        return {'X-Forwarded-For': ip} if re.match(r'^[0-9a-fA-F:.]{2,45}$', ip) else {}

    def authorised(self, any_role=False):
        """Admin session (or, with any_role, any signed-in user: viewer, user)."""
        auth = self.headers.get('Authorization', '')
        if auth in ('Bearer ', 'Bearer cookie'):   # header required: a plain cross-site request can't add it
            # the browser keeps only a placeholder; the real session is the HttpOnly mc_session cookie
            m = re.search(r'(?:^|;\s*)mc_session=([A-Za-z0-9_.\-]{10,200})', self.headers.get('Cookie', ''))
            auth = 'Bearer ' + m.group(1) if m else ''
        if not auth.startswith('Bearer ') or len(auth) > 500 or len(auth) < 17:
            return False
        hit = _auth_cache.get(auth)
        if hit and hit[0] > time.time():
            return hit[1] == 'admin' or any_role
        try:
            p = panel._raw('GET', '/settings/profile', token=auth[7:], timeout=10)
            role = p.get('permission_level') or ''
        except Exception:
            return False
        if role in ('admin', 'user', 'viewer'):
            if len(_auth_cache) > 50:
                _auth_cache.clear()
            _auth_cache[auth] = (time.time() + 60, role)
        return role == 'admin' or (any_role and role in ('user', 'viewer'))

    def route(self):
        m = re.match(r'^/__msm/api/schedule/([^/]+)(/run|/install/(\d{1,12}))?$', self.path.split('?')[0])
        if not m or not ID_RE.match(m.group(1)):
            return None, None
        if m.group(3):
            return m.group(1), int(m.group(3))
        return m.group(1), bool(m.group(2))

    def players_route(self):
        m = re.match(r'^/__msm/api/players/([^/?]+)(/fix-ids)?$', self.path.split('?')[0])
        return (m.group(1), m.group(2) or '') if m and ID_RE.match(m.group(1)) else (None, None)

    def files_route(self):
        m = re.match(r'^/__msm/api/files/([^/?]+)(/rename|/zip)?$', self.path.split('?')[0])
        return (m.group(1), m.group(2) or '') if m and ID_RE.match(m.group(1)) else (None, None)

    def query(self):
        from urllib.parse import urlparse, parse_qs
        return parse_qs(urlparse(self.path).query)

    def labels_route(self):
        m = re.match(r'^/__msm/api/backups/([^/?]+)/labels$', self.path.split('?')[0])
        return m.group(1) if m and ID_RE.match(m.group(1)) else None

    def opts_route(self):
        m = re.match(r'^/__msm/api/server-options/([^/?]+)$', self.path.split('?')[0])
        return m.group(1) if m and ID_RE.match(m.group(1)) else None

    def props_route(self):
        m = re.match(r'^/__msm/api/props/([^/?]+)$', self.path.split('?')[0])
        return m.group(1) if m and ID_RE.match(m.group(1)) else None


    # ---- transparent pass-through to the panel for /settings/users* and /settings/profile/password
    def gate(self, method):
        path = self.path.split('?')[0]
        if not GATE_RE.match(path):
            return False
        n = int(self.headers.get('Content-Length') or 0)
        raw = self.rfile.read(min(n, 100000)) if n else b''
        try:
            body = json.loads(raw or b'{}') if raw else {}
            if not isinstance(body, dict):
                body = {}
        except ValueError:
            body = {}
        err = gate_check(method, path, body)
        if err:
            self.send(400 if 'characters' in err else 403, {'error': err})
            return True
        h = {k: v for k, v in ((k, self.headers.get(k)) for k in ('Authorization', 'Cookie', 'Content-Type')) if v}
        h.update(self.client_ip_header())
        req = urllib.request.Request(PANEL + self.path, data=raw if method in ('POST', 'PUT') else None, headers=h, method=method)
        try:
            with urllib.request.urlopen(req, timeout=30) as r:
                code, data, hdrs = r.status, r.read(), r.headers
        except urllib.error.HTTPError as e:
            code, data, hdrs = e.code, e.read(), e.headers
        except Exception:
            self.send(502, {'error': 'Panel unreachable'})
            return True
        if code == 401 and path == '/settings/profile/password' and b'incorrect' in data:
            code = 400   # a wrong *current* password must not look like "signed out" to the panel's pages
        self.send_response(code)
        self.send_header('Content-Type', hdrs.get('Content-Type') or 'application/json')
        for c in hdrs.get_all('Set-Cookie') or []:
            self.send_header('Set-Cookie', c)
        self.send_header('Cache-Control', 'no-store')
        self.send_header('Content-Length', str(len(data)))
        self.end_headers()
        self.wfile.write(data)
        return True


    # ---- /login: the panel checks the password; we additionally ask for the 2FA code if it's on
    def login_gate(self):
        n = int(self.headers.get('Content-Length') or 0)
        raw = self.rfile.read(min(n, 10000)) if n else b''
        try:
            body = json.loads(raw or b'{}')
            if not isinstance(body, dict):
                body = {}
        except ValueError:
            body = {}
        otp = body.pop('otp', None)
        user = str(body.get('username') or '')
        sysu = _system_user()
        if sysu and user.strip().lower() == sysu.lower():
            # the helper's own account signs in to the panel directly (127.0.0.1:8081),
            # never through the website; refuse it here like a wrong password
            return self.send(401, {'error': 'Invalid credentials'})
        fwd = json.dumps(body).encode()
        req = urllib.request.Request(PANEL + '/login', data=fwd, headers=dict({'Content-Type': 'application/json'}, **self.client_ip_header()), method='POST')
        try:
            with urllib.request.urlopen(req, timeout=30) as r:
                code, data, hdrs = r.status, r.read(), r.headers
        except urllib.error.HTTPError as e:
            code, data, hdrs = e.code, e.read(), e.headers
        except Exception:
            return self.send(502, {'error': 'Panel unreachable'})
        if code == 200:
            with totp_lock:
                db = totp_load()
                entry = db.get(user.lower())
                if entry and entry.get('enabled'):
                    ok = totp_verify(entry, otp)
                    if ok:
                        totp_save(db)
                    else:
                        try:   # throw away the session the panel just made
                            tok = json.loads(data).get('token')
                            if tok:
                                panel._raw('POST', '/logout', token=tok, timeout=10)
                        except Exception:
                            pass
                        return self.send(401, {'error': 'Enter the 6-digit code from your authenticator app' if not otp else 'That code is wrong or expired. Try the newest one.', 'need_otp': True})
        self.send_response(code)
        self.send_header('Content-Type', hdrs.get('Content-Type') or 'application/json')
        for c in hdrs.get_all('Set-Cookie') or []:
            self.send_header('Set-Cookie', c)
        self.send_header('Cache-Control', 'no-store')
        self.send_header('Content-Length', str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    # ---- /__msm/api/2fa : status / setup / enable / disable for the signed-in user; admin reset
    def twofa(self, method):
        path = self.path.split('?')[0]
        me = whoami(self.headers)
        if not me:
            return self.send(401, {'error': 'Sign in first'})
        name = me['username'].lower()
        n = int(self.headers.get('Content-Length') or 0)
        try:
            body = json.loads(self.rfile.read(min(n, 2000)) or b'{}') if n else {}
        except ValueError:
            body = {}
        with totp_lock:
            db = totp_load()
            entry = db.get(name) or {}
            if path == '/__msm/api/2fa' and method == 'GET':
                return self.send(200, {'enabled': bool(entry.get('enabled')), 'username': me['username'],
                                       'users_with_2fa': sorted(k for k, v in db.items() if v.get('enabled')) if me.get('permission_level') == 'admin' else None})
            if path == '/__msm/api/2fa/setup' and method == 'POST':
                if entry.get('enabled'):
                    return self.send(409, {'error': 'Two-factor login is already on'})
                secret = base64.b32encode(_secrets.token_bytes(20)).decode().rstrip('=')
                db[name] = {'secret': secret, 'enabled': False, 'last': 0}
                totp_save(db)
                label = urllib.parse.quote('Minepanel:' + me['username'])
                return self.send(200, {'secret': secret, 'uri': 'otpauth://totp/%s?secret=%s&issuer=Minepanel&algorithm=SHA1&digits=6&period=30' % (label, secret)})
            if path == '/__msm/api/2fa/enable' and method == 'POST':
                if not entry.get('secret') or entry.get('enabled'):
                    return self.send(409, {'error': 'Start the setup first'})
                if not totp_verify(entry, body.get('code')):
                    return self.send(400, {'error': 'That code is wrong. Check the time on your phone and try the newest code.'})
                entry['enabled'] = True
                db[name] = entry
                totp_save(db)
                return self.send(200, {'enabled': True})
            if path == '/__msm/api/2fa/disable' and method == 'POST':
                if not entry.get('enabled'):
                    return self.send(200, {'enabled': False})
                if not totp_verify(entry, body.get('code')):
                    return self.send(400, {'error': 'That code is wrong. Enter the current code to turn it off.'})
                db.pop(name, None)
                totp_save(db)
                return self.send(200, {'enabled': False})
            m = re.fullmatch(r'/__msm/api/2fa/reset/([^/]+)', path)
            if m and method == 'POST':
                if me.get('permission_level') != 'admin':
                    return self.send(403, {'error': 'Admins only'})
                db.pop(urllib.parse.unquote(m.group(1)).lower(), None)
                totp_save(db)
                return self.send(200, {'ok': True})
        return self.send(404, {'error': 'not found'})

    def do_DELETE(self):
        if not self.gate('DELETE'):
            self.send(404, {'error': 'not found'})

    def do_GET(self):
        if self.path.split('?')[0] == '/__msm/api/cache':
            if not self.authorised():
                return self.send(401, {'error': 'Admins only'})
            return self.send(200, cache_status())
        if self.path.split('?')[0] == '/__msm/api/servers-overview':
            if not self.authorised(any_role=True):
                return self.send(401, {'error': 'Admins only'})
            return self.send(200, servers_overview())
        if self.path.split('?')[0].startswith('/__msm/api/2fa'):
            return self.twofa('GET')
        if self.path.startswith('/settings/') and self.gate('GET'):
            return
        if self.path.split('?')[0] == '/__msm/api/system-user':
            if not self.authorised():
                return self.send(401, {'error': 'Admins only'})
            try:
                with open(CREDS) as fh:
                    return self.send(200, {'username': json.load(fh).get('username', '')})
            except (OSError, ValueError):
                return self.send(200, {'username': ''})
        psid_, pop = self.players_route()
        if psid_ and not pop:
            if not self.authorised(any_role=True):
                return self.send(401, {'error': 'Admins only'})
            try:
                return self.send(200, players_info(psid_))
            except ValueError as e:
                return self.send(400, {'error': str(e)})
        fsid, fop = self.files_route()
        if fsid and fop == '':
            if not self.authorised():
                return self.send(401, {'error': 'Admins only'})
            try:
                return self.send(200, list_files(fsid, (self.query().get('path') or [''])[0]))
            except ValueError as e:
                return self.send(400, {'error': str(e)})
            except OSError as e:
                return self.send(404, {'error': e.strerror or 'Not found'})
        lsid = self.labels_route()
        if lsid:
            if not self.authorised():
                return self.send(401, {'error': 'Admins only'})
            return self.send(200, {'labels': dict(state.get('backup_labels', {}).get(lsid, {}))})
        psid = self.props_route()
        if psid:
            if not self.authorised():
                return self.send(401, {'error': 'Admins only'})
            try:
                return self.send(200, read_props(psid))
            except ValueError as e:
                return self.send(400, {'error': str(e)})
        osid = self.opts_route()
        if osid:
            if not self.authorised():
                return self.send(401, {'error': 'Admins only'})
            return self.send(200, server_options(osid))
        if self.path.split('?')[0] == '/__msm/api/cpu':
            if not self.authorised(any_role=True):
                return self.send(401, {'error': 'Admins only'})
            cpu_wanted[0] = time.time()
            return self.send(200, {'cores': CORES, 'servers': dict(cpu_now)})
        sid, run = self.route()
        if not sid or run:
            return self.send(404, {'error': 'not found'})
        if not self.authorised():
            return self.send(401, {'error': 'Admins only'})
        self.send(200, public(sid))

    def do_POST(self):
        if self.path.split('?')[0] == '/login':
            return self.login_gate()
        if self.path.split('?')[0].startswith('/__msm/api/2fa'):
            return self.twofa('POST')
        if self.path.startswith('/settings/') and self.gate('POST'):
            return
        osid = self.opts_route()
        if osid:
            if not self.authorised():
                return self.send(401, {'error': 'Admins only'})
            try:
                n = int(self.headers.get('Content-Length') or 0)
                body = json.loads(self.rfile.read(min(n, 2000)) or b'{}')
                set_server_options(osid, body)
            except (ValueError, OSError) as e:
                return self.send(400, {'error': str(e)})
            return self.send(200, server_options(osid))
        if self.path.split('?')[0] in ('/__msm/api/cache', '/__msm/api/cache/clear'):
            if not self.authorised():
                return self.send(401, {'error': 'Admins only'})
            try:
                n = int(self.headers.get('Content-Length') or 0)
                body = json.loads(self.rfile.read(min(n, 2000)) or b'{}')
            except ValueError:
                return self.send(400, {'error': 'Invalid request'})
            if self.path.split('?')[0].endswith('/clear'):
                freed = clear_cache('by hand', include_running=bool(body.get('running', cache_cfg()['running'])))
                if freed is None:
                    return self.send(409, {'error': 'Already clearing'})
                st = cache_status(); st['freed'] = freed
                return self.send(200, st)
            try:
                set_cache_cfg(body)
            except (ValueError, TypeError) as e:
                return self.send(400, {'error': str(e)})
            return self.send(200, cache_status())
        if self.path.split('?')[0] == '/__msm/api/cf-test':
            if not self.authorised():
                return self.send(401, {'error': 'Admins only'})
            return self.send(200, test_cf_key())
        psid_, pop = self.players_route()
        if psid_ and pop:
            if not self.authorised():
                return self.send(401, {'error': 'Admins only'})
            try:
                s = server_entry(psid_)
                if s and s.get('status') == 'Running':
                    return self.send(409, {'error': 'Stop the server first; while it runs, Minecraft fixes IDs itself'})
                return self.send(200, fix_player_ids(psid_))
            except ValueError as e:
                return self.send(400, {'error': str(e)})
            except OSError as e:
                return self.send(500, {'error': e.strerror or 'File error'})
        fsid, fop = self.files_route()
        if fsid and fop:
            if not self.authorised():
                return self.send(401, {'error': 'Admins only'})
            try:
                n = int(self.headers.get('Content-Length') or 0)
                body = json.loads(self.rfile.read(min(n, 200000)) or b'{}')
                if fop == '/rename':
                    rename_file(fsid, str(body.get('from') or ''), str(body.get('to') or ''))
                    return self.send(200, {'ok': True})
                paths = [str(x) for x in (body.get('paths') or [])]
                if not paths:
                    raise ValueError('Nothing selected')
                data = zip_files(fsid, paths)
                self.send_response(200)
                self.send_header('Content-Type', 'application/zip')
                self.send_header('Content-Length', str(len(data)))
                self.send_header('Cache-Control', 'no-store')
                self.end_headers()
                self.wfile.write(data)
                return
            except ValueError as e:
                return self.send(400, {'error': str(e)})
            except OSError as e:
                return self.send(400, {'error': e.strerror or 'File error'})
        lsid = self.labels_route()
        if lsid:
            if not self.authorised():
                return self.send(401, {'error': 'Admins only'})
            try:
                n = int(self.headers.get('Content-Length') or 0)
                body = json.loads(self.rfile.read(min(n, 2000)) or b'{}')
            except ValueError:
                return self.send(400, {'error': 'Invalid request'})
            if not set_backup_label(lsid, str(body.get('name') or ''), str(body.get('label') or '')):
                return self.send(400, {'error': 'Invalid name or label'})
            return self.send(200, {'ok': True})
        psid = self.props_route()
        if psid:
            if not self.authorised():
                return self.send(401, {'error': 'Admins only'})
            try:
                n = int(self.headers.get('Content-Length') or 0)
                body = json.loads(self.rfile.read(min(n, 20000)) or b'{}')
                return self.send(200, write_props(psid, body))
            except (ValueError, TypeError) as e:
                return self.send(400, {'error': str(e) or 'Invalid settings'})
            except OSError as e:
                return self.send(500, {'error': 'Could not write files: %s' % e.strerror})
        sid, run = self.route()
        if not sid:
            return self.send(404, {'error': 'not found'})
        if not self.authorised():
            return self.send(401, {'error': 'Admins only'})
        try:
            if server_entry(sid) is None:
                return self.send(404, {'error': 'No such server'})
        except Exception as e:
            return self.send(502, {'error': 'Panel unreachable: %s' % e})
        if run is not False and not isinstance(run, bool):
            if sid in running:
                return self.send(409, {'error': 'Something is already running for this server'})
            try:
                n = int(self.headers.get('Content-Length') or 0)
                label = str(json.loads(self.rfile.read(min(n, 2000)) or b'{}').get('label') or ('file %d' % run))[:120]
            except ValueError:
                label = 'file %d' % run
            threading.Thread(target=run_version, args=(sid, run, label), daemon=True).start()
            time.sleep(0.2)
            return self.send(202, public(sid))
        if run:
            if sid in running:
                return self.send(409, {'error': 'Already running'})
            threading.Thread(target=run_job, args=(sid, 'manual', True), daemon=True).start()
            time.sleep(0.2)
            return self.send(202, public(sid))
        try:
            n = int(self.headers.get('Content-Length') or 0)
            body = json.loads(self.rfile.read(min(n, 10000)) or b'{}')
            new = {}
            new['enabled'] = bool(body.get('enabled'))
            iv = int(body.get('interval'))
            if iv < MIN_INTERVAL or iv > 365 * 86400:
                raise ValueError('interval must be between 1 minute and 365 days')
            new['interval'] = iv
            parse_hhmm(body.get('start'))
            new['start'] = body['start']
            new['mode'] = 'notify' if body.get('mode') == 'notify' else 'install'
            tzname = str(body.get('tz') or '')[:64]
            new['tz'] = tzname if zone(tzname) else ''
            for k in ('backup', 'warn', 'skip_if_players', 'restart_after'):
                new[k] = bool(body.get(k, DEFAULTS[k]))
            new['warn_minutes'] = max(1, min(60, int(body.get('warn_minutes', 5))))
        except (ValueError, TypeError, KeyError) as e:
            return self.send(400, {'error': str(e) or 'Invalid settings'})
        now = int(time.time())
        with lock:
            cfg = state['servers'].setdefault(sid, {})
            cfg.update(new)
            cfg['anchor'] = anchor_for(new['start'], now, new['tz'])
            s = slot_at_or_before(cfg, now)
            cfg['last_slot'] = s  # never fire immediately on save
            save_state(state)
        # turn off the panel's own minute-based auto-check so updates don't happen twice
        if new['enabled']:
            try:
                panel.call('POST', '/servers/%s/update/config' % sid, {'update_check_interval_minutes': 0})
            except Exception:
                pass
        self.send(200, public(sid))


if __name__ == '__main__':
    threading.Thread(target=scheduler, daemon=True).start()
    threading.Thread(target=cpu_sampler, daemon=True).start()
    threading.Thread(target=log_pruner, daemon=True).start()
    threading.Thread(target=reaper, daemon=True).start()
    threading.Thread(target=port_keeper, daemon=True).start()
    threading.Thread(target=sh_fixer, daemon=True).start()
    threading.Thread(target=cache_cleaner, daemon=True).start()
    threading.Thread(target=idle_watcher, daemon=True).start()
    log('msm-updater listening on %s:%d' % LISTEN)
    ThreadingHTTPServer(LISTEN, H).serve_forever()
