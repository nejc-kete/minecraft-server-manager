/* mc-web-manager UI add-on: colored server console (served by nginx).
 * The panel writes the console as plain text into #terminalBody. This re-renders
 * that text line by line with colors (timestamps, warnings, errors, stack traces,
 * joins/leaves, chat, server messages, the Done line, typed commands).
 * The text itself is unchanged; it's put into the page as text, never as HTML.
 */
(function () {
  'use strict';
  var body = document.getElementById('terminalBody');
  if (!body) return;

  var css = document.createElement('style');
  css.textContent = [
    '#terminalBody .cc-ts{color:#6b6b6b}',
    '#terminalBody .cc-thr{color:#7c8a9e}',
    '#terminalBody .cc-w{color:#fbbf24}',
    '#terminalBody .cc-e{color:#f87171}',
    '#terminalBody .cc-st{color:#b45454}',
    '#terminalBody .cc-j{color:#4ade80}',
    '#terminalBody .cc-l{color:#fb923c}',
    '#terminalBody .cc-c{color:#67e8f9}',
    '#terminalBody .cc-cn{color:#a78bfa}',
    '#terminalBody .cc-ok{color:#22c55e;font-weight:600}',
    '#terminalBody .cc-cmd{color:#22c55e}'
  ].join('\n');
  document.head.appendChild(css);

  var ANSI = /\x1b\[[0-9;]*[A-Za-z]/g;
  // [13:42:28] [main/FATAL] [ne.mi.se.ServerMain/]: message
  var HEAD = /^(\[(?:\d{1,2}[A-Za-z]{3}\d{4} )?\d{1,2}:\d{2}:\d{2}(?:\.\d+)?\])(\s*)(\[[^\]]*?\/(INFO|WARN|WARNING|ERROR|FATAL|DEBUG|TRACE)\](?:\s*\[[^\]]*\])?:?)?(.*)$/;

  function classify(level, msg, whole) {
    if (/^\s+at\s|^\s+\.\.\.\s\d+\s(more|common frames omitted)|^\s+~\[/.test(whole)) return 'cc-st';
    if (/^(Caused by:|Suppressed:)|^[\w.$]+(Exception|Error|Throwable)(:|$)/.test(whole.trim())) return 'cc-e';
    if (level === 'ERROR' || level === 'FATAL') return 'cc-e';
    if (level === 'WARN' || level === 'WARNING') return 'cc-w';
    if (/Done \([\d.]+s\)!/.test(msg)) return 'cc-ok';
    if (/\bjoined the game\b/.test(msg)) return 'cc-j';
    if (/\bleft the game\b|\blost connection\b/.test(msg)) return 'cc-l';
    if (/^\s*(\[Not Secure\]\s*)?<[^>]{1,40}>\s/.test(msg)) return 'cc-c';
    if (/^\s*\[(Server|Rcon|CONSOLE)\]\s/.test(msg)) return 'cc-cn';
    if (/^>\s?\S/.test(whole)) return 'cc-cmd';
    return '';
  }
  function span(cls, text) { var s = document.createElement('span'); if (cls) s.className = cls; s.textContent = text; return s; }

  // Renders a chunk of complete lines (chunk may end without '\n' = partial last line).
  // Returns {frag, nodes, lineNode, lineOff, inTrace}; offsets are relative to the chunk.
  function render(text, inTrace) {
    var nodes = [], lineNode = [], lineOff = [];
    var lines = text.split('\n'), off = 0;
    function add(n) { nodes.push(n); }
    for (var i = 0; i < lines.length; i++) {
      var last = i === lines.length - 1;
      var line = lines[i];
      if (last && line === '') break;           // chunk ended with '\n'
      lineNode.push(nodes.length); lineOff.push(off);
      var m = HEAD.exec(line);
      if (m) {
        var level = m[4] ? m[4].toUpperCase() : '';
        var msg = m[5];
        var cls = classify(level, msg, msg);
        inTrace = cls === 'cc-e';
        add(span('cc-ts', m[1]));
        if (m[2]) add(document.createTextNode(m[2]));
        if (m[3]) add(span('cc-thr', m[3]));
        add(span(cls, msg));
      } else {
        var c = classify('', line, line);
        if (!c && inTrace && /^\s/.test(line)) c = 'cc-st';
        if (c === 'cc-e' || c === 'cc-st') inTrace = true; else if (line.trim()) inTrace = false;
        add(span(c, line));
      }
      if (!last) add(document.createTextNode('\n'));
      off += line.length + 1;
    }
    return { nodes: nodes, lineNode: lineNode, lineOff: lineOff, inTrace: !!inTrace };
  }

  // Cache of the last render, limited to complete lines (text ends with '\n').
  var cache = null; // {text, nodes, lineNode, lineOff, inTrace}

  // Where in the new text can we reuse cached lines? Returns {j: cached line index, at: offset in new text} or null.
  function findReuse(text) {
    if (!cache || !cache.text) return null;
    if (text.length >= cache.text.length && text.startsWith(cache.text)) return { j: 0, at: 0 };
    // log buffer was trimmed at the top: look for the new text's 1st (or 2nd, if the 1st is cut) line among cached line starts
    var tries = [0], nl = text.indexOf('\n');
    if (nl >= 0) tries.push(nl + 1);
    for (var t = 0; t < tries.length; t++) {
      var at = tries[t], e = text.indexOf('\n', at);
      if (e < 0) continue;
      var first = text.slice(at, e + 1);
      for (var j = 0; j < cache.lineOff.length; j++) {
        var k = cache.lineOff[j];
        if (!cache.text.startsWith(first, k)) continue;
        var rest = cache.text.length - k;
        if (text.length - at >= rest && text.startsWith(cache.text.slice(k), at)) return { j: j, at: at };
      }
    }
    return null;
  }

  // What is on screen: cached complete lines + the nodes of a partial last line.
  var partial = [];
  var desc = Object.getOwnPropertyDescriptor(Node.prototype, 'textContent');
  function nativeSet(v) { desc.set.call(body, v); }

  function apply(raw) {
    var text = String(raw == null ? '' : raw).replace(ANSI, '');
    var reuse = findReuse(text);
    var out = { nodes: [], lineNode: [], lineOff: [], inTrace: false };
    function push(r, baseOff) {
      var base = out.nodes.length;
      for (var i = 0; i < r.lineNode.length; i++) { out.lineNode.push(base + r.lineNode[i]); out.lineOff.push(baseOff + r.lineOff[i]); }
      for (var n = 0; n < r.nodes.length; n++) out.nodes.push(r.nodes[n]);
      out.inTrace = r.inTrace;
    }
    var pos = 0, i;
    if (reuse) {
      // keep the DOM; only drop what scrolled out at the top and the old partial line
      for (i = 0; i < partial.length; i++) if (partial[i].parentNode === body) body.removeChild(partial[i]);
      var j = reuse.j, k = cache.lineOff[j], from = cache.lineNode[j];
      for (i = 0; i < from; i++) if (cache.nodes[i].parentNode === body) body.removeChild(cache.nodes[i]);
      if (reuse.at > 0) {
        var head = render(text.slice(0, reuse.at), false);
        var f0 = document.createDocumentFragment();
        for (i = 0; i < head.nodes.length; i++) f0.appendChild(head.nodes[i]);
        body.insertBefore(f0, body.firstChild);
        push(head, 0);
      }
      var r0 = { nodes: cache.nodes.slice(from), lineNode: [], lineOff: [], inTrace: cache.inTrace };
      for (i = j; i < cache.lineNode.length; i++) { r0.lineNode.push(cache.lineNode[i] - from); r0.lineOff.push(cache.lineOff[i] - k); }
      push(r0, reuse.at);
      pos = reuse.at + cache.text.length - k;
    } else {
      nativeSet('');
    }
    var tail = text.slice(pos), cut = tail.lastIndexOf('\n') + 1;
    var frag = document.createDocumentFragment();
    if (cut > 0) {
      var rt = render(tail.slice(0, cut), out.inTrace);
      for (i = 0; i < rt.nodes.length; i++) frag.appendChild(rt.nodes[i]);
      push(rt, pos);
    }
    cache = { text: text.slice(0, pos + cut), nodes: out.nodes, lineNode: out.lineNode, lineOff: out.lineOff, inTrace: out.inTrace };
    partial = [];
    if (cut < tail.length) {
      var rp = render(tail.slice(cut), out.inTrace);
      for (i = 0; i < rp.nodes.length; i++) frag.appendChild(rp.nodes[i]);
      partial = rp.nodes;
    }
    body.appendChild(frag);
  }

  var busy = false;
  function write(v) {
    var atBottom = body.scrollHeight - body.scrollTop - body.clientHeight < 40;
    busy = true;
    try { apply(v); }
    catch (e) { cache = null; partial = []; nativeSet(v); }
    finally { busy = false; }
    if (atBottom || body.dataset.ccFirst !== '1') { body.scrollTop = body.scrollHeight; body.dataset.ccFirst = '1'; }
  }

  // The panel always writes the console with body.textContent = ...; catch that and update only what changed.
  var hooked = false;
  try {
    Object.defineProperty(body, 'textContent', {
      configurable: true,
      get: function () { return desc.get.call(body); },
      set: function (v) { write(v); }
    });
    hooked = true;
  } catch (e) {}

  // Fallback: anything that changes the console another way gets a full re-colour.
  function recolor() {
    if (busy) return;
    if (body.children.length || !body.firstChild) return;
    cache = null; partial = [];
    write(desc.get.call(body));
  }

  new MutationObserver(recolor).observe(body, { childList: true, characterData: true, subtree: false });
  recolor();
})();
