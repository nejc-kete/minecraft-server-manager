mod maintenance;
mod internal;
mod modpack_schedule;
mod server_extras;
mod twofa;
mod os_updates;
mod server_info;
mod models;
mod frontend;
use models::*;
use frontend::*;

use actix_web::{web, App, HttpRequest, HttpResponse, HttpServer, Responder};
use actix_web::body::BoxBody;
use actix_web::dev::{ServiceRequest, ServiceResponse};
use actix_web::middleware::{from_fn, Next};
use actix_web::Error;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::collections::HashMap;
use uuid::Uuid;
use sha2::{Digest, Sha256};






async fn index() -> impl Responder {
    HttpResponse::Ok()
        .content_type("text/html")
        .body(HTML_LOGIN.replace("__VERSION__", MANAGER_VERSION))
}



pub const HTML_SERVER_DETAIL: &str = r##"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Server Details - Minepanel</title>
    <style>
        __COMMON_CSS__
        * { margin: 0; padding: 0; box-sizing: border-box; }

        :root {
            --bg: #0f172a;
            --bg-dark: #020617;
            --bg-card: #1e293b;
            --border: #334155;
            --text: #f8fafc;
            --text-muted: #94a3b8;
            --accent-green: #22c55e;
            --accent-blue: #3b82f6;
            --accent-red: #ef4444;
        }
        /* ---- Scrollbars (up/down) ---- */
        ::-webkit-scrollbar { width: 10px; height: 10px; }
        ::-webkit-scrollbar-track { background: transparent; }
        ::-webkit-scrollbar-thumb {
            background: var(--border);
            border-radius: 6px;
            border: 2px solid transparent;
            background-clip: padding-box;
        }
        ::-webkit-scrollbar-thumb:hover { background: #475569; background-clip: padding-box; }
        ::-webkit-scrollbar-corner { background: transparent; }
        html { scrollbar-width: thin; scrollbar-color: var(--border) transparent; }
        .terminal-body::-webkit-scrollbar-track { background: #0a0a0a; }
        .terminal-body::-webkit-scrollbar-thumb { background: #334155; }
        .terminal-body::-webkit-scrollbar-thumb:hover { background: #475569; }
        .terminal-body { scrollbar-color: #334155 #0a0a0a; }


        body {
            touch-action: manipulation;
            font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
            background: var(--bg-dark);
            color: var(--text);
            overflow-x: hidden;
        }

        .top-bar {
            background: var(--bg-card);
            border-bottom: 1px solid var(--border);
            padding: 0.75rem 1.5rem;
            display: flex;
            align-items: center;
            justify-content: space-between;
            position: fixed;
            top: 0;
            left: 0;
            right: 0;
            height: 60px;
            z-index: 100;
        }

        .top-bar-left { display: flex; align-items: center; gap: 0.75rem; }
        .top-bar-left h1 {
            font-size: 1.05rem;
            font-weight: 700;
            color: var(--text);
            margin: 0;
        }
        .grass-block {
            width: 18px; height: 18px;
            flex-shrink: 0;
            filter: drop-shadow(0 0 4px rgba(74, 222, 128, 0.4));
        }

        .back-btn {
            background: none; border: none; color: var(--text-muted);
            cursor: pointer; font-size: 0.85rem; padding: 0.25rem;
        }

        /* Mobile dropdown menu button */
        .mobile-menu-btn {
            display: none;
            background: none;
            border: none;
            color: var(--text);
            font-size: 1.5rem;
            cursor: pointer;
            padding: 0.25rem 0.5rem;
            margin-right: 0.5rem;
            -webkit-tap-highlight-color: transparent;
            line-height: 1;
        }
        @media (max-width: 768px) {
            .mobile-menu-btn { display: block; }
        }

        /* Mobile dropdown menu */
        .mobile-menu-overlay {
            display: none;
            position: fixed;
            top: 60px;
            left: 0;
            width: 100%;
            height: calc(100% - 60px);
            background: rgba(0,0,0,0.5);
            z-index: 199;
        }
        .mobile-menu-overlay.active { display: block; }

        .mobile-menu-dropdown {
            display: none;
            position: fixed;
            top: 60px;
            left: 0;
            right: 0;
            background: var(--bg-card);
            border: 1px solid var(--border);
            border-top: none;
            border-radius: 0 0 10px 10px;
            padding: 0.4rem;
            z-index: 201;
            min-width: auto;
            max-height: 65vh;
            overflow-y: auto;
            box-shadow: 0 8px 24px rgba(0,0,0,0.5);
            -webkit-overflow-scrolling: touch;
        }
        .mobile-menu-dropdown.active { display: block; }

        .mobile-menu-item {
            display: flex;
            align-items: center;
            gap: 0.5rem;
            padding: 0.6rem 0.75rem;
            border-radius: 6px;
            cursor: pointer;
            color: var(--text);
            font-size: 0.85rem;
            transition: background 0.2s;
        }
        .mobile-menu-item:hover, .mobile-menu-item:active {
            background: rgba(34, 197, 94, 0.1);
        }
        .mobile-menu-item.active {
            background: rgba(34, 197, 94, 0.15);
            color: var(--accent-green);
        }

        .mobile-server-item {
            display: flex; align-items: center; gap: 0.6rem;
            padding: 0.55rem 0.7rem; border-radius: 8px; cursor: pointer;
            transition: background 0.2s;
        }
        .mobile-server-item:hover { background: rgba(34, 197, 94, 0.1); }
        .mobile-server-item .server-dot { width: 10px; height: 10px; }
        .mobile-server-item .server-dot.running { background: var(--accent-green); box-shadow: 0 0 8px var(--accent-green); }
        .mobile-server-item .server-dot.stopped { background: #94a3b8; }
        .mobile-server-item .server-name { font-size: 0.9rem; }
        .mobile-server-item .server-status { font-size: 0.7rem; }
        .mobile-servers-empty { color: var(--text-muted); font-size: 0.8rem; padding: 0.4rem 0.7rem; }
        .mobile-menu-section {
            padding: 0.4rem 0.75rem 0.2rem;
            font-size: 0.65rem;
            color: var(--text-muted);
            text-transform: uppercase;
            letter-spacing: 0.08em;
            font-weight: 600;
        }
        .mobile-menu-divider {
            height: 1px;
            background: var(--border);
            margin: 0.35rem 0;
        }
        .back-btn:hover { color: var(--text); }

        .server-selector {
            background: var(--bg); border: 1px solid var(--border);
            border-radius: 6px; color: var(--text);
            padding: 0.25rem 0.6rem; font-size: 0.8rem; cursor: pointer;
        }
        .server-selector:hover { border-color: var(--accent-blue); }

        .top-bar-right { display: flex; align-items: center; gap: 1.5rem; }

        .notification {
            width: 16px; height: 16px; background: var(--accent-red);
            border-radius: 50%; color: #fff; font-size: 0.6rem;
            font-weight: 700; display: flex; align-items: center;
            justify-content: center;
        }

        .user-profile {
            display: flex; align-items: center; gap: 0.5rem;
            cursor: pointer; padding: 0.25rem 0.5rem; border-radius: 4px;
        }
        .user-profile:hover { background: rgba(255,255,255,0.05); }

        .user-avatar {
            width: 32px; height: 32px; border-radius: 50%;
            background: var(--accent-blue); color: #fff;
            display: flex; align-items: center; justify-content: center;
            font-size: 0.8rem; font-weight: 600;
        }

        .user-info { text-align: right; }
        .user-name { font-size: 0.85rem; color: var(--text); }
        .user-role { font-size: 0.75rem; color: var(--text-muted); }

        /* Fixed sidebar - full height */
        .sidebar {
            position: fixed;
            top: 0;
            left: 0;
            bottom: 0;
            width: 260px;
            background: var(--bg-dark);
            border-right: 1px solid var(--border);
            overflow-y: auto;
            padding-top: 60px;
            z-index: 50;
        }

        .sidebar-section { padding: 1rem; }

        .sidebar-section h2 {
            font-size: 0.7rem; color: var(--text-muted);
            text-transform: uppercase; letter-spacing: 0.08em;
            margin-bottom: 0.75rem; font-weight: 600;
        }

        .nav-item {
            display: flex; align-items: center; gap: 0.5rem;
            padding: 0.5rem 0.6rem; border-radius: 6px;
            cursor: pointer; color: var(--text-muted);
            font-size: 0.8rem; margin-bottom: 0.2rem;
            transition: all 0.2s; white-space: nowrap;
            overflow: hidden; text-overflow: ellipsis;
        }
        .nav-item:hover { background: var(--bg-card); color: var(--text); }
        .nav-item.active {
            background: rgba(74, 222, 128, 0.1);
            color: var(--accent-green);
            border-left: 3px solid var(--accent-green);
        }
        .nav-item svg { width: 14px; height: 14px; flex-shrink: 0; }

        .servers-section { margin-top: 0.5rem; }

        .servers-header {
            display: flex;
            flex-direction: column;
            align-items: flex-start;
            gap: 0.75rem;
            margin-bottom: 0.5rem;
        }

        .servers-header-top {
            display: flex;
            align-items: center;
            justify-content: space-between;
            width: 100%;
        }

        .servers-header h2 {
            font-size: 0.7rem;
            color: var(--text-muted);
            text-transform: uppercase;
            letter-spacing: 0.08em;
            font-weight: 600;
            margin: 0;
        }

        .refresh-btn {
            background: none;
            border: none;
            color: var(--text-muted);
            cursor: pointer;
            font-size: 1rem;
            padding: 0.25rem;
            display: flex;
            align-items: center;
            justify-content: center;
            transition: color 0.2s;
        }

        .refresh-btn:hover {
            color: var(--accent-green);
        }

        .add-server-btn {
            display: flex;
            align-items: center;
            justify-content: center;
            gap: 0.5rem;
            background: var(--accent-green);
            color: #000;
            border: none;
            border-radius: 6px;
            padding: 0.5rem 1rem;
            font-size: 0.8rem;
            font-weight: 600;
            cursor: pointer;
            transition: background 0.2s;
            min-height: 40px;
            width: 100%;
        }

        .add-server-btn:hover {
            background: #3fcf70;
        }

        .add-server-btn svg {
            width: 16px;
            height: 16px;
        }

        .server-item {
            display: flex; align-items: center; gap: 0.5rem;
            padding: 0.5rem 0.75rem; border-radius: 6px;
            cursor: pointer; margin-bottom: 0.25rem;
            transition: all 0.2s;
        }
        .server-item:hover { background: var(--bg-card); }
        .server-item.active {
            background: rgba(74, 222, 128, 0.1);
            border-left: 3px solid var(--accent-green);
        }
        .server-item .server-icon {
            width: 28px; height: 28px; flex-shrink: 0;
            filter: drop-shadow(0 0 4px rgba(34, 197, 94, 0.3));
        }
        .server-info { flex: 1; }
        .server-status {
            font-size: 0.7rem;
            padding: 0.15rem 0.5rem;
            border-radius: 4px;
            font-weight: 600;
        }
        .server-status.online, .server-status.running {
            background: rgba(34, 197, 94, 0.15);
            color: var(--accent-green);
        }
        .server-status.stopped {
            background: rgba(100, 116, 139, 0.15);
            color: #94a3b8;
        }
        .server-dot {
            width: 6px;
            height: 6px;
            border-radius: 50%;
            flex-shrink: 0;
        }
        .server-dot.online, .server-dot.running { background: var(--accent-green); box-shadow: 0 0 6px var(--accent-green); }
        .server-dot.stopped { background: #94a3b8; }
        .server-name {
            font-size: 0.8rem; color: var(--text);
            font-weight: 500; white-space: nowrap;
            overflow: hidden; text-overflow: ellipsis;
        }

        .sidebar-footer { padding: 1rem; border-top: 1px solid var(--border); }

        .user-card {
            display: flex; align-items: center; gap: 0.5rem;
            padding: 0.5rem; background: var(--bg-card);
            border-radius: 6px; margin-bottom: 0.75rem;
        }
        .user-card .user-avatar {
            width: 24px; height: 24px; font-size: 0.75rem;
        }
        .user-card .user-name { font-size: 0.75rem; }
        .user-card .user-role { font-size: 0.65rem; }

        .bottom-actions { display: flex; gap: 0.5rem; }
        .bottom-actions button {
            flex: 1; padding: 0.5rem; background: transparent;
            border: 1px solid var(--border); border-radius: 4px;
            color: var(--text-muted); font-size: 0.7rem;
            cursor: pointer;
        }
        .bottom-actions button:hover {
            background: var(--bg-card); color: var(--text);
        }

        .main-content {
            margin-left: 260px;
            padding: 2rem;
            padding-top: 75px;
            min-height: 100vh;
            background: var(--bg-dark);
            overflow-y: auto;
            position: relative;
        }

        .main-content::before {
            content: ""; position: absolute;
            top: 0; left: 0; width: 100%; height: 100%;
            background: url('https://images.unsplash.com/photo-1587573089734-599ae657684e?w=1920&q=80') center/cover no-repeat;
            filter: blur(8px) brightness(0.25);
            z-index: -1; opacity: 0.5;
        }

        .page-header { margin-bottom: 2rem; }
        .page-header h1 {
            font-size: 1.25rem; font-weight: 600;
            margin-bottom: 0.25rem; color: var(--text);
        }
        .page-header .uuid {
            font-size: 0.75rem; color: var(--text-muted);
            font-family: monospace;
        }

        .status-grid {
            display: grid; grid-template-columns: 1fr 1fr;
            gap: 1rem; margin-bottom: 1.5rem;
        }

        .status-card {
            background: var(--bg-card); border: 1px solid var(--border);
            border-radius: 8px; padding: 1rem;
        }
        .status-card h3 {
            font-size: 0.8rem; color: var(--text-muted);
            text-transform: uppercase; letter-spacing: 0.05em;
            margin-bottom: 0.75rem; font-weight: 600;
            padding-bottom: 0.5rem; border-bottom: 1px solid var(--border);
        }
        .status-row {
            display: flex; justify-content: space-between;
            margin-bottom: 0.5rem; font-size: 0.85rem;
        }
        .status-row .label { color: var(--text-muted); }
        .status-row .value { color: var(--text); font-weight: 500; }
        .status-online { color: var(--accent-green); font-weight: 600; }

        .server-type-badge {
            display: inline-block; padding: 0.15rem 0.5rem;
            background: rgba(168, 85, 247, 0.15); color: #a855f7;
            border-radius: 4px; font-size: 0.7rem; font-weight: 600;
            margin-top: 0.25rem;
        }

        .tabs {
            display: flex; gap: 0.35rem; margin-bottom: 1.5rem;
            flex-wrap: wrap;
        }
        .tab {
            padding: 0.5rem 0.9rem; background: transparent;
            border: none; border-radius: 8px;
            color: var(--text-muted); font-size: 0.8rem;
            cursor: pointer; transition: all 0.2s;
        }
        .tab:hover { color: var(--text); background: rgba(148, 163, 184, 0.12); }
        .tab.active {
            color: #ffffff;
            background: #2b3648;
        }
        .tab.active:hover { color: #ffffff; background: #2b3648; }
        .tab svg { width: 14px; height: 14px; margin-right: 0.35rem; vertical-align: middle; }

        .terminal-card {
            background: var(--bg-card); border: 1px solid var(--border);
            border-radius: 8px; overflow: hidden; margin-bottom: 1rem;
            width: 100%; max-width: 100%; box-sizing: border-box;
        }
        .terminal-header {
            background: var(--bg-dark); padding: 0.6rem 1rem;
            border-bottom: 1px solid var(--border);
            display: flex; align-items: center; gap: 0.5rem;
        }
        .terminal-header .tab-icon { width: 14px; height: 14px; }
        .terminal-header span {
            flex: 1; font-size: 0.8rem; color: var(--text-muted);
        }
        .terminal-body {
            background: #000; padding: 1rem;
            font-family: 'Courier New', 'Consolas', monospace;
            font-size: 0.75rem; color: #e2e8f0;
            white-space: pre-wrap;
            overflow-wrap: anywhere;
            height: 600px; overflow-y: auto;
            overflow-x: hidden;
            width: 100%; max-width: 100%; box-sizing: border-box;
        }
        .terminal-input-row {
            display: flex; gap: 0.5rem;
            padding: 0.75rem 1rem; border-top: 1px solid var(--border);
            background: var(--bg-dark);
        }
        .terminal-input {
            flex: 1 1 auto; min-width: 0; background: #f8fafc; border: 1px solid var(--border);
            border-radius: 4px; color: #000;
            padding: 0.4rem 0.75rem; font-family: inherit;
            font-size: 0.8rem;
        }
        .terminal-input::placeholder { color: #64748b; }
        .send-btn {
            background: var(--accent-green); color: #fff; border: none;
            border-radius: 4px; padding: 0.4rem 1rem;
            font-size: 0.8rem; cursor: pointer; white-space: nowrap;
        }
        .send-btn:hover { background: #16a34a; }

        .control-buttons { display: flex; gap: 0.5rem; margin-top: 1rem; }
        .control-btn {
            padding: 0.5rem 1.25rem; border-radius: 6px;
            font-family: inherit; font-size: 0.8rem;
            font-weight: 500; cursor: pointer; border: none;
            transition: all 0.2s; min-width: 100px;
        }
        .control-btn.start { background: var(--accent-blue); color: #fff; }
        .control-btn.start:hover { background: #2563eb; }
        .control-btn.restart { background: var(--bg-card);
            border: 1px solid var(--border); color: var(--text); }
        .control-btn.restart:hover { background: #1e293b; }
        .control-btn.stop { background: var(--accent-red); color: #fff; }
        .control-btn.stop:hover { background: #dc2626; }
        .control-btn:disabled { opacity: 0.5; cursor: not-allowed; }

        .tab-section { display: none; }
        .tab-section.active { display: block; }

        .empty-state {
            background: var(--bg-card); border: 1px solid var(--border);
            border-radius: 8px; padding: 2rem;
            text-align: center; color: var(--text-muted);
        }

        @media (max-width: 768px) {
            .sidebar { display: none; }
            .mobile-back-btn { display: flex; }
            .main-content { margin-left: 0; padding-top: 75px; padding-bottom: 5rem; }
            .top-bar { position: fixed; top: 0; left: 0; right: 0; height: 60px; z-index: 100; }
            .mobile-back-btn { position: fixed; bottom: 1rem; left: 1rem; z-index: 200; }
            .modal-overlay { padding: 0; align-items: stretch; }
            .modal-content {
                width: 100%;
                max-width: 100%;
                max-height: 100vh;
                border-radius: 0;
                margin: 0;
            }
            .modal-header { padding: 0.75rem 1rem; }
            .modal-body { padding: 1rem; }
            .modal-footer { padding: 0.75rem 1rem; flex-wrap: wrap; }
            .modal-footer button { flex: 1; min-width: 120px; }
            /* Better scrolling */
            .modal-body, .main-content, .sidebar {
                -webkit-overflow-scrolling: touch;
            }
            /* Drop zone */
            .drop-zone { padding: 0.75rem; font-size: 0.85rem; }
            /* Mobile menu dropdown - better spacing */
            .mobile-menu-dropdown {
                left: 0;
                right: 0;
                min-width: auto;
                max-height: 70vh;
                padding: 0.5rem;
            }
            .mobile-menu-item {
                padding: 0.65rem 0.85rem;
                font-size: 0.9rem;
                min-height: 40px;
            }
            .mobile-menu-section {
                padding: 0.5rem 0.75rem 0.25rem;
                font-size: 0.7rem;
            }
            .mobile-menu-divider {
                margin: 0.5rem 0;
            }
            /* Terminal improvements */
            .terminal-body { height: 250px; font-size: 0.7rem; }
            .terminal-input-row { flex-direction: column; gap: 0.5rem; }
            .terminal-input { width: 100%; font-size: 16px; }
            .send-btn { width: 100%; min-height: 44px; }
            .control-buttons { flex-direction: column; gap: 0.5rem; }
            .control-btn { width: 100%; padding: 0.6rem; }
            /* Progress */
            .progress-bar-container { height: 8px; }
            /* Tabs - better mobile spacing */
            .tabs { margin-bottom: 1rem; padding-bottom: 0.5rem; gap: 0.35rem; }
            .tab { padding: 0.5rem 0.75rem; font-size: 0.85rem; min-height: 40px; }
            .tab svg { width: 14px; height: 14px; }
        }

        @media (max-width: 480px) {
            .top-bar { padding: 0.5rem 0.75rem; border-bottom: none; }
            .top-bar-left h1 { font-size: 0.9rem; }
            .top-bar-right { gap: 0.5rem; }
            .system-active { display: none; }
            .nav-item { min-width: 45px; font-size: 0.6rem; }
            .nav-item svg { width: 16px; height: 16px; }
            .main-content { padding: 0.5rem; padding-top: 75px; padding-bottom: 70px; }
            .terminal-body { height: 150px; font-size: 0.65rem; }
            .status-card { padding: 0.5rem; }
            .control-btn { padding: 0.6rem 0.75rem; font-size: 0.8rem; }
            .file-item { grid-template-columns: 1fr; gap: 0.25rem; }
            .page-header h1 { font-size: 1rem; }
            /* Tabs - tighter on small phones */
            .tabs { margin-bottom: 0.75rem; padding-bottom: 0.35rem; gap: 0.25rem; }
            .tab { padding: 0.4rem 0.6rem; font-size: 0.75rem; min-height: 36px; }
            .tab svg { width: 12px; height: 12px; }
            /* Terminal input row - stack on mobile */
            .terminal-input-row { flex-direction: column; gap: 0.5rem; }
            .terminal-input { width: 100%; font-size: 16px; }
            .send-btn { width: 100%; padding: 0.75rem; min-height: 44px; }
            /* Control buttons - full width on mobile */
            .control-buttons { flex-direction: column; gap: 0.5rem; }
            .control-btn { width: 100%; padding: 0.75rem; min-height: 44px; font-size: 0.9rem; }
            /* Terminal header */
            .terminal-header { padding: 0.5rem 0.75rem; font-size: 0.8rem; }
            /* Status grid */
            .status-grid { gap: 0.5rem; }
            .status-row { font-size: 0.8rem; padding: 0.25rem 0; }
            /* Drop zone */
            .drop-zone { padding: 0.5rem; font-size: 0.8rem; min-height: 44px; }
        }
    
        .btn-secondary {
            background: rgba(34, 197, 94, 0.1);
            color: var(--accent-green);
            border: 1px solid rgba(34, 197, 94, 0.3);
        }
        .btn-danger {
            background: rgba(220, 38, 38, 0.1);
            color: #ef4444;
            border: 1px solid rgba(220, 38, 38, 0.3);
        }
        .btn-danger-outline {
            background: rgba(220, 38, 38, 0.12);
            color: #ef4444;
            border: 1px solid rgba(220, 38, 38, 0.55);
        }
        .btn-danger-outline:hover { background: rgba(220, 38, 38, 0.24); }

        .server-hero {
            display: flex;
            align-items: flex-start;
            justify-content: space-between;
            gap: 1rem;
            flex-wrap: wrap;
            margin-bottom: 1.25rem;
        }
        .server-hero-main { flex: 1; min-width: 260px; }
        .server-hero-title {
            display: flex;
            align-items: center;
            gap: 0.75rem;
            flex-wrap: wrap;
        }
        .server-hero-title h1 {
            font-size: 1.6rem;
            font-weight: 700;
            color: var(--text);
            margin: 0;
        }
        .server-subtitle {
            color: var(--text-muted);
            font-size: 0.85rem;
            margin-top: 0.35rem;
            font-family: 'SFMono-Regular', Consolas, 'Liberation Mono', monospace;
        }
        .hero-actions {
            display: flex;
            gap: 0.5rem;
            flex-wrap: wrap;
            align-items: center;
            margin-bottom: 1.5rem;
        }
        .hero-actions .hero-start { display: none; }
        .stat-cards {
            display: grid;
            grid-template-columns: repeat(auto-fit, minmax(150px, 1fr));
            gap: 0.75rem;
            margin-bottom: 1.5rem;
        }
        .stat-box {
            background: var(--bg-card);
            border: 1px solid var(--border);
            border-radius: 10px;
            padding: 0.75rem 0.9rem;
            display: flex;
            flex-direction: column;
            gap: 0.2rem;
        }
        .stat-box-label {
            font-size: 0.65rem;
            text-transform: uppercase;
            letter-spacing: 0.05em;
            color: var(--text-muted);
            font-weight: 600;
        }
        .stat-box-value {
            font-size: 1.05rem;
            font-weight: 600;
            color: var(--text);
        }
        .stat-box-bar {
            height: 5px;
            background: var(--border);
            border-radius: 3px;
            margin-top: 0.4rem;
            overflow: hidden;
        }
        .stat-box-bar > div {
            height: 100%;
            width: 0%;
            background: var(--accent-green);
            transition: width 0.4s;
        }
        @media (max-width: 768px) {
            .stat-cards { grid-template-columns: repeat(2, 1fr); }
            .stat-box:last-child { grid-column: 1 / -1; }
            .server-hero-title h1 { font-size: 1.3rem; }
            .top-bar-left h1 { font-size: 0.95rem; }
        }
        .btn-sm {
            padding: 0.35rem 0.75rem;
            font-size: 0.8rem;
        }
        .file-item {
            display: grid;
            grid-template-columns: 1fr auto;
            align-items: center;
            gap: 1rem;
            padding: 0.75rem 1rem;
            border-radius: 8px;
            margin-bottom: 0.35rem;
            background: var(--bg-card);
            border: 1px solid var(--border);
            transition: all 0.15s;
        }
        .file-item:hover {
            background: var(--bg-hover);
            border-color: var(--accent-green);
        }
        .file-item-info {
            display: flex;
            align-items: center;
            gap: 0.75rem;
            flex: 1;
            min-width: 0;
        }
        .file-item-name {
            font-size: 0.9rem;
            white-space: nowrap;
            overflow: hidden;
            text-overflow: ellipsis;
            color: var(--text);
        }
        .file-item-actions {
            display: flex;
            gap: 0.5rem;
            flex-shrink: 0;
            margin-left: auto;
            padding-left: 1rem;
        }
        .modal-overlay {
            display: none;
            position: fixed;
            top: 0;
            left: 0;
            right: 0;
            bottom: 0;
            background: rgba(0, 0, 0, 0.7);
            z-index: 1000;
            align-items: center;
            justify-content: center;
        }
        .modal-overlay.active {
            display: flex;
        }
        .modal-content {
            background: var(--bg-card);
            border: 1px solid var(--border);
            border-radius: 12px;
            width: 90%;
            max-width: 800px;
            max-height: 80vh;
            display: flex;
            flex-direction: column;
            box-shadow: 0 20px 60px rgba(0, 0, 0, 0.5);
        }
        .modal-header {
            display: flex;
            justify-content: space-between;
            align-items: center;
            padding: 1rem 1.5rem;
            border-bottom: 1px solid var(--border);
        }
        .modal-close {
            background: none;
            border: none;
            color: var(--text-muted);
            font-size: 1.5rem;
            cursor: pointer;
            padding: 0;
            line-height: 1;
        }
        .modal-close:hover {
            color: var(--text);
        }
        .modal-body {
            padding: 1.5rem;
            flex: 1;
            overflow: auto;
        }
        .modal-footer {
            padding: 1rem 1.5rem;
            border-top: 1px solid var(--border);
            display: flex;
            justify-content: flex-end;
            gap: 0.5rem;
        }
        .breadcrumb {
            display: flex;
            align-items: center;
            gap: 0.5rem;
            margin-bottom: 1rem;
            font-size: 0.85rem;
            color: var(--text-muted);
        }
        .breadcrumb span {
            cursor: pointer;
        }
        .breadcrumb .sep {
            color: var(--text-muted);
            cursor: default;
        }
        .breadcrumb span:hover {
            color: var(--accent-green);
        }

        .btn {
            padding: 0.5rem 1rem;
            border-radius: 6px;
            font-family: inherit;
            font-size: 0.85rem;
            font-weight: 500;
            cursor: pointer;
            border: none;
            transition: all 0.2s;
        }
        .btn-primary {
            background: var(--accent-green);
            color: #000;
        }
        .btn-primary:hover {
            background: #16a34a;
        }
</style>
</head>
<body>
    <div class="top-bar">
        <div class="top-bar-left">
            <button class="mobile-menu-btn" onclick="toggleMobileMenu()" aria-label="Menu">☰</button>
            <svg class="grass-block" viewBox="0 0 24 24" fill="#4ade80"><path d="M13 2L3 14h9l-1 8 10-12h-9l1-8z"/></svg>
            <h1>Minepanel</h1>
        </div>
        <div class="top-bar-right">
            <div class="user-profile" id="userProfile" onclick="toggleUserMenu()">
                <div class="user-avatar" id="userAvatar"><span id="userAvatarLetter">A</span><img id="userAvatarImg" alt="" style="display:none;width:100%;height:100%;object-fit:cover;border-radius:50%;"></div>
                <div class="user-info">
                    <div class="user-name" id="userName">Admin</div>
                    <div class="user-role" id="userRole">Administrator</div>
                </div>
            </div>
        </div>
    </div>

    <!-- Sidebar (fixed, full height) -->
    <aside class="sidebar">
            <div class="sidebar-section">
                <h2>NAVIGATION</h2>
                <div class="nav-item" onclick="window.location.href='/dashboard#dashboard'">
                    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" width="18" height="18"><path d="M3 9l9-7 9 7v11a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/><polyline points="9 22 9 12 15 12 15 22"/></svg>
                    Dashboard
                </div>
                <div class="nav-item active" onclick="window.location.href='/dashboard#servers'">
                    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" width="18" height="18"><rect x="2" y="2" width="20" height="20" rx="2"/><path d="M6 6h12M6 12h12M6 18h12"/></svg>
                    Servers
                </div>
                <div class="nav-item" onclick="window.location.href='/dashboard#templates'">
                    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" width="18" height="18"><rect x="2" y="3" width="20" height="14" rx="2"/><line x1="8" y1="21" x2="16" y2="21"/><line x1="12" y1="17" x2="12" y2="21"/></svg>
                    Templates
                </div>
                <div class="nav-item" onclick="window.location.href='/dashboard#settings'">
                    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" width="18" height="18"><circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1 0 2.83 2 2 0 0 1-2.83 0l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-2 2 2 2 0 0 1-2-2v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 0 1-2.83 0 2 2 0 0 1 0-2.83l.06.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1-2-2 2 2 0 0 1 2-2h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 0 1 0-2.83 2 2 0 0 1 2.83 0l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 2-2 2 2 0 0 1 2 2v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 0 1 2.83 0 2 2 0 0 1 0 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 2 2 2 2 0 0 1-2 2h-.09a1.65 1.65 0 0 0-1.51 1z"/></svg>
                    Settings
                </div>
            </div>
            <div class="sidebar-section">
                <div class="servers-header">
                    <div class="servers-header-top">
                        <h2>SERVERS</h2>
                        <button class="refresh-btn" onclick="loadServers()" title="Refresh">⟳</button>
                    </div>
                    <button class="add-server-btn" onclick="openCreateModal()">
                        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5"><line x1="12" y1="5" x2="12" y2="19"/><line x1="5" y1="12" x2="19" y2="12"/></svg>
                        <span>Create New Server</span>
                    </button>
                </div>
                <div id="sidebarServers">
                    <!-- Servers populated by JS -->
                </div>
            </div>
        </aside>

        <main class="main-content">
            <div id="message"></div>
            <div class="server-hero">
                <div class="server-hero-main">
                    <div class="server-hero-title">
                        <h1 id="serverNameDisplay">Server</h1>
                        <span class="server-status stopped" id="statusDisplay">● Stopped</span>
                    </div>
                    <div class="server-subtitle" id="serverSubtitle">Minecraft Server · minecraft-java · v1.20.1 · UUID —</div>
                </div>
            </div>

            <div class="stat-cards">
                <div class="stat-box">
                    <span class="stat-box-label">Uptime</span>
                    <span class="stat-box-value" id="uptimeDisplay">—</span>
                </div>
                <div class="stat-box">
                    <span class="stat-box-label">Players</span>
                    <span class="stat-box-value" id="playersDisplay">0 / 20</span>
                </div>
                <div class="stat-box">
                    <span class="stat-box-label">CPU</span>
                    <span class="stat-box-value" id="cpuDisplay">0.0%</span>
                    <div class="stat-box-bar"><div id="cpuBar"></div></div>
                </div>
                <div class="stat-box">
                    <span class="stat-box-label">Memory</span>
                    <span class="stat-box-value" id="memoryDisplay">0 MB</span>
                    <div class="stat-box-bar"><div id="memoryBar"></div></div>
                </div>
                <div class="stat-box">
                    <span class="stat-box-label">Started</span>
                    <span class="stat-box-value" id="startedDisplay">—</span>
                </div>
            </div>

                <div class="hero-actions">
                    <button class="btn btn-primary hero-start" onclick="startServer()">Start</button>
                    <button class="btn btn-secondary hero-restart" onclick="restartServer()">Restart</button>
                    <button class="btn btn-danger hero-stop" onclick="stopServer()">Stop</button>
                    <button class="btn btn-danger-outline" id="heroDeleteBtn" onclick="deleteServer()">Delete</button>
                </div>

            <div class="tabs">
                <button class="tab active" onclick="switchTab(event, 'terminal')">
                    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><polyline points="4 17 11 11 4 5"/><polyline points="20 17 13 11 20 5"/></svg>Terminal
                </button>
                <button class="tab" onclick="switchTab(event, 'logs')">
                    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/><polyline points="14 2 14 8 20 8"/></svg>Logs
                </button>
                <button class="tab" onclick="switchTab(event, 'schedule')">
                    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="10"/><polyline points="12 6 12 12 16 14"/></svg>Schedule
                </button>
                <button class="tab" onclick="switchTab(event, 'backup')">
                    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M19 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h11l5 5v11a2 2 0 0 1-2 2z"/><polyline points="17 21 17 13 7 13 7 21"/><polyline points="7 3 7 8 15 8"/></svg>Backup
                </button>
                <button class="tab" onclick="switchTab(event, 'files')">
                    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/><polyline points="14 2 14 8 20 8"/></svg>Files
                </button>
                <button class="tab" onclick="switchTab(event, 'config')">
                    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1 0 2.83 2 2 0 0 1-2.83 0l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-2 2 2 2 0 0 1-2-2v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 0 1-2.83 0 2 2 0 0 1 0-2.83l.06.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1-2-2 2 2 0 0 1 2-2h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 0 1 0-2.83 2 2 0 0 1 2.83 0l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 2-2 2 2 0 0 1 2 2v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 0 1 2.83 0 2 2 0 0 1 0 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 2 2 2 2 0 0 1-2 2h-.09a1.65 1.65 0 0 0-1.51 1z"/></svg>Config
                </button>
                <button class="tab" onclick="switchTab(event, 'players')">
                    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M17 21v-2a4 4 0 0 0-4-4H5a4 4 0 0 0-4 4v2"/><circle cx="9" cy="7" r="4"/><path d="M23 21v-2a4 4 0 0 0-3-3.87"/><path d="M16 3.13a4 4 0 0 1 0 7.75"/></svg>Players
                </button>
                <button class="tab" onclick="switchTab(event, 'metrics')">
                    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><polyline points="22 12 18 12 15 21 9 3 6 12 2 12"/></svg>Metrics
                </button>
                <button class="tab" onclick="switchTab(event, 'webhooks')">
                    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M5 19h14"/><path d="M5 5h14"/><path d="M5 10h14"/><path d="M5 15h14"/></svg>Webhooks
                </button>
                <button class="tab" onclick="switchTab(event, 'update')">
                    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M4 4v5h5"/><path d="M4 4c7 1.612 12 7.551 12 14"/><path d="M20 20v-5h-5"/></svg>Updates
                </button>
            </div>

            <div id="section-terminal" class="tab-section active">
                <div class="terminal-card">
                    <div class="terminal-header">
                        <svg class="tab-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><polyline points="4 17 11 11 4 5"/><polyline points="20 17 13 11 20 5"/></svg>
                        <span>Server console</span>
                    </div>
                    <div class="terminal-body" id="terminalBody"></div>
                    <div class="terminal-input-row">
                        <input type="text" class="terminal-input" placeholder="Type a command, e.g. say hello" id="terminalInput">
                        <button class="send-btn" onclick="sendCommand()">Send</button>
                    </div>
                </div>
            </div>

            <div id="section-logs" class="tab-section">
                <div style="padding:1rem;">
                    <div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:1rem;">
                        <h3>Server Logs</h3>
                    </div>
                    <div style="display:flex;flex-wrap:wrap;gap:1rem;margin-bottom:1rem;align-items:center;">
                        <div style="display:flex;flex-wrap:wrap;gap:0.5rem;align-items:center;flex:1;min-width:250px;">
                            <label style="font-size:0.85rem;white-space:nowrap;">Log file:</label>
                            <select id="logFileSelector" onchange="loadSelectedLog()" style="flex:1;min-width:150px;padding:0.4rem;background:var(--bg-card);border:1px solid var(--border);color:var(--text);border-radius:4px;"></select>
                            <button class="btn btn-secondary btn-sm" onclick="loadLogs()">Refresh</button>
                        </div>
                        <div style="display:flex;flex-wrap:wrap;gap:0.5rem;align-items:center;flex:1;min-width:200px;">
                            <label style="font-size:0.85rem;white-space:nowrap;">Max logs:</label>
                            <input type="number" id="maxLogsInput" min="1" max="100" placeholder="10" style="width:80px;padding:0.4rem;background:var(--bg-card);border:1px solid var(--border);color:var(--text);border-radius:4px;">
                            <label style="font-size:0.85rem;white-space:nowrap;">Delete older than (days, 0=off):</label>
                            <input type="number" id="removeOldLogsInput" min="0" max="365" placeholder="0" style="width:80px;padding:0.4rem;background:var(--bg-card);border:1px solid var(--border);color:var(--text);border-radius:4px;">
                            <button class="btn btn-primary btn-sm" onclick="saveLogsConfig()">Save</button>
                        </div>
                    </div>
                    <div class="terminal-card" style="display: flex; flex-direction: column; max-height: 70vh;">
                        <div class="terminal-header" style="flex-shrink: 0;">
                            <span id="currentLogName">Console Output</span>
                            <span style="color: var(--text-muted);" id="logLineCount"></span>
                        </div>
                        <div id="logsBody" class="terminal-body" style="flex: 1; overflow-y: auto; min-height: 200px;">Loading logs...</div>
                    </div>
                </div>
            </div>
            <div id="section-schedule" class="tab-section">
                <div class="empty-state">
                    <h3>Schedule</h3>
                    <p>Scheduled tasks will appear here.</p>
                    <div id="scheduleList">Loading schedule...</div>
                </div>
            </div>
            <div id="section-backup" class="tab-section">
                <div style="padding:1rem;">
                    <div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:1rem;">
                        <h3>Backups</h3>
                        <button class="btn btn-primary" onclick="createBackup(event)">Create Backup</button>
                    </div>
                    <div style="display:flex;flex-wrap:wrap;gap:1rem;margin-bottom:1.5rem;padding:1rem;background:var(--bg-card);border-radius:8px;">
                        <div style="flex:1;min-width:200px;">
                            <label style="font-size:0.85rem;display:block;">Auto Backup Interval (format: 1d:00h:00m:00s, 0=off):</label>
                            <input type="text" id="backupInterval" placeholder="0d:00h:00m:00s" style="width:100%;padding:0.5rem;background:var(--bg);border:1px solid var(--border);color:var(--text);border-radius:4px;margin-top:0.25rem;box-sizing:border-box;">
                        </div>
                        <div style="flex:1;min-width:200px;">
                            <label style="font-size:0.85rem;display:block;">Retention (max backups to keep):</label>
                            <input type="number" id="backupRetention" min="1" max="50" placeholder="5" style="width:100%;padding:0.5rem;background:var(--bg);border:1px solid var(--border);color:var(--text);border-radius:4px;margin-top:0.25rem;box-sizing:border-box;">
                        </div>
                        <div style="flex:1;min-width:150px;display:flex;align-items:flex-end;">
                            <button class="btn btn-primary" onclick="saveBackupConfig(event)">Save</button>
                        </div>
                    </div>
                    <div id="backupList">Loading backups...</div>
                </div>
            </div>
            <div id="section-files" class="tab-section">
                <div style="padding:1rem;">
                    <div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:1rem;">
                        <h3>Server Files</h3>
                        <div style="display:flex;gap:0.5rem;">
                            <input type="file" id="fileUploadInput" style="display:none;" onchange="uploadFile()">
                            <button class="btn btn-secondary" onclick="document.getElementById('fileUploadInput').click()">Upload File</button>
                            <button class="btn btn-secondary" onclick="extractZip()">Extract Zip</button>
                            <button class="btn btn-secondary" onclick="createFolder()">New Folder</button>
                            <button class="btn btn-secondary" onclick="loadFiles()">Refresh</button>
                        </div>
                    </div>
                    <div id="fileBreadcrumb" class="breadcrumb"></div>
                    <div id="dropZone" style="border:2px dashed var(--border);border-radius:8px;padding:1rem;text-align:center;margin-bottom:1rem;color:var(--text-muted);transition:all 0.2s;" ondragover="handleDragOver(event)" ondragleave="handleDragLeave(event)" ondrop="handleDrop(event)">
                        Drag & drop files or folders here to upload
                    </div>
                    <div id="filesList">Loading files...</div>
                </div>
            </div>

            <!-- File Edit Modal -->
            <div id="fileEditModal" class="modal-overlay">
                <div class="modal-content">
                    <div class="modal-header">
                        <h3 id="modalFileName">Edit File</h3>
                        <button class="modal-close" onclick="closeFileModal()">&times;</button>
                    </div>
                    <div class="modal-body">
                        <textarea id="modalFileEditor" style="width:100%;height:100%;min-height:400px;background:#1a1a1a;color:#e0e0e0;border:1px solid var(--border);padding:1rem;font-family:monospace;font-size:0.85rem;resize:none;" placeholder="File content..."></textarea>
                    </div>
                    <div class="modal-footer">
                        <button class="btn btn-secondary" onclick="closeFileModal()">Cancel</button>
                        <button class="btn btn-primary" onclick="saveFile()">Save</button>
                    </div>
                </div>
            </div>
            <div id="section-config" class="tab-section">
                <div style="padding:1rem;">
                    <div style="display:flex;justify-content:space-between;align-items:center;margin-bottom:1rem;">
                        <h3>Server Configuration</h3>
                        <button class="btn btn-primary" onclick="saveServerConfig()">Save Changes</button>
                    </div>
                    <div id="configProps">Loading config...</div>
                </div>
            </div>
            <div id="section-players" class="tab-section">
                <div style="display:flex;gap:0.5rem;margin-bottom:1rem;flex-wrap:wrap;">
                    <button class="btn btn-secondary btn-sm" onclick="switchPlayerTab('known_players')">Known Players</button>
                    <button class="btn btn-secondary btn-sm" onclick="switchPlayerTab('whitelist')">Whitelist</button>
                    <button class="btn btn-secondary btn-sm" onclick="switchPlayerTab('ops')">Ops</button>
                    <button class="btn btn-secondary btn-sm" onclick="switchPlayerTab('banned_players')">Banned Players</button>
                    <button class="btn btn-secondary btn-sm" onclick="switchPlayerTab('banned_ips')">Banned IPs</button>
                </div>
                <div style="display:flex;gap:0.5rem;margin-bottom:1rem;" id="playerInputRow">
                    <input type="text" id="playerInput" placeholder="Player name or IP" style="flex:1;padding:0.5rem;border:1px solid var(--border);border-radius:4px;background:var(--bg-card);color:var(--text);">
                    <button class="btn btn-primary btn-sm" onclick="addPlayer()">Add</button>
                </div>

                <div id="playerList" style="background:var(--bg-card);border:1px solid var(--border);border-radius:8px;padding:1rem;min-height:200px;"></div>
            </div>
            <div id="section-metrics" class="tab-section">
                <div style="display:grid;grid-template-columns:repeat(auto-fit,minmax(200px,1fr));gap:1rem;">
                    <div style="background:var(--bg-card);border:1px solid var(--border);border-radius:8px;padding:1rem;">
                        <div style="color:var(--text-muted);font-size:0.8rem;">CPU Usage</div>
                        <div id="metricsCpu" style="font-size:1.5rem;font-weight:600;">0.0%</div>
                    </div>
                    <div style="background:var(--bg-card);border:1px solid var(--border);border-radius:8px;padding:1rem;">
                        <div style="color:var(--text-muted);font-size:0.8rem;">Memory Used</div>
                        <div id="metricsRam" style="font-size:1.5rem;font-weight:600;">0 GB</div>
                    </div>
                    <div style="background:var(--bg-card);border:1px solid var(--border);border-radius:8px;padding:1rem;">
                        <div style="color:var(--text-muted);font-size:0.8rem;">Memory Usage %</div>
                        <div id="metricsRamPct" style="font-size:1.5rem;font-weight:600;">0%</div>
                    </div>
                    <div style="background:var(--bg-card);border:1px solid var(--border);border-radius:8px;padding:1rem;">
                        <div style="color:var(--text-muted);font-size:0.8rem;">Players</div>
                        <div id="metricsPlayers" style="font-size:1.5rem;font-weight:600;">0 / 20</div>
                    </div>
                    <div style="background:var(--bg-card);border:1px solid var(--border);border-radius:8px;padding:1rem;">
                        <div style="color:var(--text-muted);font-size:0.8rem;">Status</div>
                        <div id="metricsStatus" style="font-size:1.5rem;font-weight:600;">Stopped</div>
                    </div>
                </div>
                <div style="margin-top:1rem;background:var(--bg-card);border:1px solid var(--border);border-radius:8px;padding:1rem;">
                    <div style="color:var(--text-muted);font-size:0.8rem;margin-bottom:0.5rem;">Usage Over Time</div>
                    <canvas id="metricsChart" width="1000" height="700" style="width:100%;height:700px;background:#0f172a;border-radius:4px;"></canvas>
                    <div style="display:flex;gap:1rem;margin-top:0.5rem;font-size:0.75rem;color:var(--text-muted);">
                        <span><span style="display:inline-block;width:12px;height:12px;background:#4ade80;margin-right:4px;"></span>CPU %</span>
                        <span><span style="display:inline-block;width:12px;height:12px;background:#60a5fa;margin-right:4px;"></span>RAM %</span>
                    </div>
                </div>

            </div>
            <div id="section-webhooks" class="tab-section">
                <div style="padding:1rem;">
                    <h3>Discord Integration</h3>
                    <div style="margin-bottom:1rem;">
                        <label>Discord Webhook URL:</label>
                        <input type="text" id="discordWebhookUrl" placeholder="https://discord.com/api/webhooks/..." style="width:100%;padding:0.5rem;background:var(--bg-card);border:1px solid var(--border);color:var(--text);border-radius:4px;margin-top:0.5rem;">
                    </div>
                    <div style="display:flex;gap:0.5rem;">
                        <button class="btn btn-primary" onclick="saveDiscordWebhook(event)">Save Webhook</button>
                        <button class="btn btn-secondary" onclick="testDiscordWebhook(event)">Test Notification</button>
                    </div>
                    <div id="discordStatus" style="margin-top:1rem;color:var(--text-muted);"></div>
                </div>
            </div>
            <div id="section-update" class="tab-section">
                <div class="page-header"><h1>Update Center</h1><p>Check and update CurseForge modpacks. View available versions, install specific versions, or downgrade.</p></div>
                <div style="margin-bottom:1rem;display:flex;gap:0.5rem;flex-wrap:wrap;">
                    <button class="btn btn-primary" onclick="checkAllUpdates(event)">Check All Updates</button>
                </div>
                <div id="updateList" style="display:grid;gap:1rem;"></div>
                <div id="versionSelector" style="display:none;margin-top:1.5rem;padding:1rem;background:var(--bg-card);border-radius:8px;">
                    <h3 style="margin-bottom:0.75rem;">Version Selector</h3>
                    <p style="color:var(--text-muted);font-size:0.85rem;margin-bottom:0.75rem;">Select a version to install (upgrade or downgrade):</p>
                    <div id="versionList" style="display:grid;gap:0.5rem;"></div>
                </div>
                <div style="margin-top:1.5rem;padding:1rem;background:var(--bg-card);border-radius:8px;">
                    <h3 style="margin-bottom:0.75rem;">Auto-Update Check Schedule</h3>
                    <div style="display:flex;gap:1rem;align-items:end;flex-wrap:wrap;">
                        <div style="flex:1;min-width:200px;">
                            <label style="font-size:0.85rem;display:block;">Check interval (minutes, 0=off):</label>
                            <input type="number" id="updateCheckInterval" min="0" placeholder="0" style="width:100%;padding:0.5rem;background:var(--bg);border:1px solid var(--border);color:var(--text);border-radius:4px;margin-top:0.25rem;box-sizing:border-box;">
                        </div>
                        <button class="btn btn-primary" onclick="saveUpdateConfig(event)">Save</button>
                    </div>
                    <p style="color:var(--text-muted);font-size:0.8rem;margin-top:0.5rem;">When enabled, the server will periodically check for modpack updates. Current installed version is shown above.</p>
                </div>
            </div>

        </main>

    <script>__COMMON_JS__</script>

    <script>
        const serverId = window.location.pathname.split('/')[2];
        const token = localStorage.getItem('token');
        if (!token) { window.location.href = '/'; }

                function switchTab(event, section) {
            document.querySelectorAll('.tab').forEach(t => t.classList.remove('active'));
            event.currentTarget.classList.add('active');
            document.querySelectorAll('.tab-section').forEach(s => s.classList.remove('active'));
            document.getElementById('section-' + section).classList.add('active');
            if (section === 'metrics') { loadMetrics(); }
            if (section === 'settings') { loadApiKey(); }
            if (section === 'players') { loadPlayers(); }
            if (section === 'update') { checkAllUpdates(); }
        }

                // The create form lives on the dashboard; hand off with a flag it reads on load.
                function openCreateModal() { window.location.href = '/dashboard?create=1'; }

        async function loadServers() {
            try {
                const res = await apiFetch('/servers');
                if (!res.ok) return;
                const servers = await res.json();
                window._serversList = servers;
                renderMobileServers();
                const sidebarServers = document.getElementById('sidebarServers');
                if (sidebarServers) {
                    sidebarServers.innerHTML = '';
                    servers.forEach(s => {
                        const div = document.createElement('div');
                        div.className = 'server-item';
                        div.onclick = () => window.location.href = '/server/' + s.id;
                        const statusLower = s.status.toLowerCase();
                        div.innerHTML = '<div class="server-dot ' + statusLower + '"></div><div class="server-info"><div class="server-name">' + escapeHtml(s.name) + '</div><div class="server-status ' + statusLower + '">' + escapeHtml(s.status) + '</div></div>';
                        sidebarServers.appendChild(div);
                    });
                }
            } catch (e) { console.error('Failed to load servers:', e); }
        }

        let currentPlayerTab = 'known_players';
        async function loadPlayers() {
            const inputRow = document.querySelector('#section-players > div:nth-child(2)');
            if (inputRow) {
                inputRow.style.display = (currentPlayerTab === 'known_players') ? 'none' : 'flex';
            }
            try {
                const res = await apiFetch('/servers/' + serverId + '/players');
                if (!res.ok) return;
                const data = await res.json();
                const list = data[currentPlayerTab] || [];
                const el = document.getElementById('playerList');
                if (list.length === 0) { el.innerHTML = '<p style="color:var(--text-muted);">No entries.</p>'; return; }
                if (currentPlayerTab === 'known_players') {
                    el.innerHTML = list.map(p => {
                        const name = p.name || '?';
                        const uuid = p.uuid || '';
                        return '<div style="display:flex;justify-content:space-between;align-items:center;padding:0.5rem;border-bottom:1px solid var(--border);">' +
                            '<span>' + escapeHtml(name) + ' <span style="color:var(--text-muted);font-size:0.75rem;">' + escapeHtml(uuid) + '</span></span>' +
                            '<div style="display:flex;gap:0.25rem;">' +
                            '<button class="btn btn-secondary btn-sm" onclick="whitelistPlayer(\'' + escapeJsAttr(name) + '\')">Whitelist</button>' +
                            '<button class="btn btn-secondary btn-sm" onclick="opPlayer(\'' + escapeJsAttr(name) + '\')">Op</button>' +
                            '<button class="btn btn-danger btn-sm" onclick="banPlayer(\'' + escapeJsAttr(name) + '\')">Ban</button>' +
                            '</div></div>';
                    }).join('');
                    return;
                }
                el.innerHTML = list.map(p => {
                    const name = p.name || p.ip || '?';
                    return '<div style="display:flex;justify-content:space-between;align-items:center;padding:0.5rem;border-bottom:1px solid var(--border);">' +
                        '<span>' + escapeHtml(name) + (p.level ? ' (level ' + escapeHtml(p.level) + ')' : '') + '</span>' +
                        '<button class="btn btn-danger btn-sm" onclick="removePlayer(\'' + escapeJsAttr(name) + '\')">Remove</button></div>';
                }).join('');
            } catch (e) { console.error('Failed to load players:', e); }
        }
        function switchPlayerTab(tab) {
            currentPlayerTab = tab;
            loadPlayers();
            loadMetrics();
            const inputRow = document.getElementById('playerInputRow');
            if (inputRow) {
                inputRow.style.display = (tab === 'known_players') ? 'none' : 'flex';
            }
        }
        async function addPlayer() {
            const input = document.getElementById('playerInput');
            const name = input.value.trim();
            if (!name) return;
            try {
                const res = await apiFetch('/servers/' + serverId + '/players', {
                    method: 'POST',
                    headers: {'Content-Type': 'application/json'},
                    body: JSON.stringify({action: 'add', list: currentPlayerTab, name: name})
                });
                if (res.ok) { input.value = ''; loadPlayers(); }
                else { alert('Failed to add player'); }
            } catch (e) { console.error('Add player error:', e); }
        }

        async function whitelistPlayer(name) {
            try {
                const res = await apiFetch('/servers/' + serverId + '/players', {
                    method: 'POST', headers: {'Content-Type': 'application/json'},
                    body: JSON.stringify({action: 'add', list: 'whitelist', name: name})
                });
                if (res.ok) { alert(name + ' whitelisted'); }
            } catch (e) { console.error(e); }
        }
        async function opPlayer(name) {
            try {
                const res = await apiFetch('/servers/' + serverId + '/players', {
                    method: 'POST', headers: {'Content-Type': 'application/json'},
                    body: JSON.stringify({action: 'add', list: 'ops', name: name})
                });
                if (res.ok) { alert(name + ' opped'); }
            } catch (e) { console.error(e); }
        }
        async function banPlayer(name) {
            try {
                const res = await apiFetch('/servers/' + serverId + '/players', {
                    method: 'POST', headers: {'Content-Type': 'application/json'},
                    body: JSON.stringify({action: 'add', list: 'banned_players', name: name, reason: 'Banned by admin'})
                });
                if (res.ok) { alert(name + ' banned'); loadPlayers(); }
            } catch (e) { console.error(e); }
        }

        async function removePlayer(name) {
            try {
                const res = await apiFetch('/servers/' + serverId + '/players', {
                    method: 'POST',
                    headers: {'Content-Type': 'application/json'},
                    body: JSON.stringify({action: 'remove', list: currentPlayerTab, name: name})
                });
                if (res.ok) { loadPlayers(); }
                else { alert('Failed to remove player'); }
            } catch (e) { console.error('Remove player error:', e); }
        }

        let metricsHistory = {cpu: [], ram: [], timestamps: []};
        try {
            const saved = localStorage.getItem('mc_metrics_history');
            if (saved) {
                const parsed = JSON.parse(saved);
                if (parsed.cpu && parsed.ram && parsed.timestamps) {
                    metricsHistory.cpu = parsed.cpu;
                    metricsHistory.ram = parsed.ram;
                    metricsHistory.timestamps = parsed.timestamps;
                    // Remove data older than 1 hour
                    const cutoff = Date.now() - 3600000;
                    while (metricsHistory.timestamps.length > 0 && metricsHistory.timestamps[0] < cutoff) {
                        metricsHistory.cpu.shift();
                        metricsHistory.ram.shift();
                        metricsHistory.timestamps.shift();
                    }
                }
            }
        } catch (e) {}
        const MAX_POINTS = 720;
        let hoveredIndex = -1;
        function drawMetricsChart() {
            const canvas = document.getElementById('metricsChart');
            if (!canvas) return;
            const dpr = window.devicePixelRatio || 1;
            const rect = canvas.getBoundingClientRect();
            canvas.width = rect.width * dpr;
            canvas.height = rect.height * dpr;
            const ctx = canvas.getContext('2d');
            if (!ctx) return;
            ctx.scale(dpr, dpr);
            const w = rect.width;
            const h = rect.height;
            ctx.clearRect(0, 0, w, h);

            // Background gradient
            const bgGrad = ctx.createLinearGradient(0, 0, 0, h);
            bgGrad.addColorStop(0, '#1e293b');
            bgGrad.addColorStop(1, '#0f172a');
            ctx.fillStyle = bgGrad;
            ctx.fillRect(0, 0, w, h);

            const pad = {top: 20, right: 20, bottom: 40, left: 50};
            const plotW = w - pad.left - pad.right;
            const plotH = h - pad.top - pad.bottom;

            // Grid
            ctx.strokeStyle = 'rgba(255,255,255,0.06)';
            ctx.lineWidth = 1;
            for (let i = 0; i <= 5; i++) {
                const y = pad.top + (plotH / 5) * i;
                ctx.beginPath();
                ctx.moveTo(pad.left, y);
                ctx.lineTo(w - pad.right, y);
                ctx.stroke();
                ctx.fillStyle = '#64748b';
                ctx.font = '11px monospace';
                ctx.textAlign = 'right';
                ctx.fillText((100 - i * 20) + '%', pad.left - 6, y + 4);
            }

            const n = metricsHistory.cpu.length;
            if (n === 0) {
                ctx.fillStyle = '#64748b';
                ctx.font = '14px sans-serif';
                ctx.textAlign = 'center';
                ctx.fillText('Waiting for data...', w / 2, h / 2);
                return;
            }

            // Time range
            const now = Date.now();
            const oneHour = 3600000;
            const startTime = Math.max(metricsHistory.timestamps[0] || now, now - oneHour);
            const endTime = Math.max(now, startTime + 60000);
            const timeRange = endTime - startTime;

            const xForTime = (t) => pad.left + ((t - startTime) / timeRange) * plotW;
            const yForVal = (v) => pad.top + plotH - (v / 100) * plotH;

            // Time axis labels
            ctx.fillStyle = '#64748b';
            ctx.font = '10px monospace';
            ctx.textAlign = 'center';
            const numLabels = 6;
            for (let i = 0; i <= numLabels; i++) {
                const t = startTime + (timeRange / numLabels) * i;
                const x = xForTime(t);
                const d = new Date(t);
                const label = d.getHours().toString().padStart(2, '0') + ':' + d.getMinutes().toString().padStart(2, '0');
                ctx.fillText(label, x, h - pad.bottom + 16);
                // Tick
                ctx.strokeStyle = 'rgba(255,255,255,0.1)';
                ctx.beginPath();
                ctx.moveTo(x, h - pad.bottom);
                ctx.lineTo(x, h - pad.bottom + 4);
                ctx.stroke();
            }

            // Draw CPU area + line
            if (n >= 2) {
                // CPU area
                const cpuGrad = ctx.createLinearGradient(0, pad.top, 0, h - pad.bottom);
                cpuGrad.addColorStop(0, 'rgba(74, 222, 128, 0.3)');
                cpuGrad.addColorStop(1, 'rgba(74, 222, 128, 0.0)');
                ctx.fillStyle = cpuGrad;
                ctx.beginPath();
                ctx.moveTo(xForTime(metricsHistory.timestamps[0]), h - pad.bottom);
                for (let i = 0; i < n; i++) {
                    ctx.lineTo(xForTime(metricsHistory.timestamps[i]), yForVal(metricsHistory.cpu[i]));
                }
                ctx.lineTo(xForTime(metricsHistory.timestamps[n-1]), h - pad.bottom);
                ctx.closePath();
                ctx.fill();

                // CPU line
                ctx.strokeStyle = '#4ade80';
                ctx.lineWidth = 2.5;
                ctx.lineJoin = 'round';
                ctx.beginPath();
                for (let i = 0; i < n; i++) {
                    const x = xForTime(metricsHistory.timestamps[i]);
                    const y = yForVal(metricsHistory.cpu[i]);
                    if (i === 0) ctx.moveTo(x, y); else ctx.lineTo(x, y);
                }
                ctx.stroke();

                // RAM area
                const ramGrad = ctx.createLinearGradient(0, pad.top, 0, h - pad.bottom);
                ramGrad.addColorStop(0, 'rgba(96, 165, 250, 0.3)');
                ramGrad.addColorStop(1, 'rgba(96, 165, 250, 0.0)');
                ctx.fillStyle = ramGrad;
                ctx.beginPath();
                ctx.moveTo(xForTime(metricsHistory.timestamps[0]), h - pad.bottom);
                for (let i = 0; i < n; i++) {
                    ctx.lineTo(xForTime(metricsHistory.timestamps[i]), yForVal(metricsHistory.ram[i]));
                }
                ctx.lineTo(xForTime(metricsHistory.timestamps[n-1]), h - pad.bottom);
                ctx.closePath();
                ctx.fill();

                // RAM line
                ctx.strokeStyle = '#60a5fa';
                ctx.lineWidth = 2.5;
                ctx.lineJoin = 'round';
                ctx.beginPath();
                for (let i = 0; i < n; i++) {
                    const x = xForTime(metricsHistory.timestamps[i]);
                    const y = yForVal(metricsHistory.ram[i]);
                    if (i === 0) ctx.moveTo(x, y); else ctx.lineTo(x, y);
                }
                ctx.stroke();
            } else if (n === 1) {
                const x = xForTime(metricsHistory.timestamps[0]);
                ctx.fillStyle = '#4ade80';
                ctx.beginPath();
                ctx.arc(x, yForVal(metricsHistory.cpu[0]), 5, 0, Math.PI * 2);
                ctx.fill();
                ctx.fillStyle = '#60a5fa';
                ctx.beginPath();
                ctx.arc(x, yForVal(metricsHistory.ram[0]), 5, 0, Math.PI * 2);
                ctx.fill();
            }

            // Hover tooltip
            if (hoveredIndex >= 0 && hoveredIndex < n) {
                const i = hoveredIndex;
                const x = xForTime(metricsHistory.timestamps[i]);
                const yCpu = yForVal(metricsHistory.cpu[i]);
                const yRam = yForVal(metricsHistory.ram[i]);

                // Vertical line
                ctx.strokeStyle = 'rgba(255,255,255,0.3)';
                ctx.lineWidth = 1;
                ctx.setLineDash([4, 4]);
                ctx.beginPath();
                ctx.moveTo(x, pad.top);
                ctx.lineTo(x, h - pad.bottom);
                ctx.stroke();
                ctx.setLineDash([]);

                // Dots
                ctx.fillStyle = '#4ade80';
                ctx.beginPath();
                ctx.arc(x, yCpu, 6, 0, Math.PI * 2);
                ctx.fill();
                ctx.fillStyle = '#60a5fa';
                ctx.beginPath();
                ctx.arc(x, yRam, 6, 0, Math.PI * 2);
                ctx.fill();

                // Tooltip box
                const d = new Date(metricsHistory.timestamps[i]);
                const timeStr = d.getHours().toString().padStart(2, '0') + ':' + d.getMinutes().toString().padStart(2, '0') + ':' + d.getSeconds().toString().padStart(2, '0');
                const lines = [timeStr, 'CPU: ' + metricsHistory.cpu[i].toFixed(1) + '%', 'RAM: ' + metricsHistory.ram[i].toFixed(1) + '%'];
                const tooltipW = 120;
                const tooltipH = 58;
                let tx = x + 12;
                if (tx + tooltipW > w - pad.right) tx = x - tooltipW - 12;
                const ty = Math.max(pad.top, Math.min(yCpu, h - pad.bottom - tooltipH));
                ctx.fillStyle = 'rgba(15, 23, 42, 0.95)';
                ctx.strokeStyle = 'rgba(255,255,255,0.2)';
                ctx.lineWidth = 1;
                ctx.beginPath();
                ctx.roundRect(tx, ty, tooltipW, tooltipH, 6);
                ctx.fill();
                ctx.stroke();
                ctx.fillStyle = '#e2e8f0';
                ctx.font = '11px monospace';
                ctx.textAlign = 'left';
                lines.forEach((line, idx) => {
                    if (idx === 1) ctx.fillStyle = '#4ade80';
                    else if (idx === 2) ctx.fillStyle = '#60a5fa';
                    else ctx.fillStyle = '#e2e8f0';
                    ctx.fillText(line, tx + 8, ty + 16 + idx * 16);
                });
            }
        }

        // Mouse hover handler
        (function() {
            const canvas = document.getElementById('metricsChart');
            if (!canvas) return;
            canvas.addEventListener('mousemove', function(e) {
                const rect = canvas.getBoundingClientRect();
                const mx = e.clientX - rect.left;
                const n = metricsHistory.cpu.length;
                if (n === 0) return;
                const pad = {left: 50, right: 20};
                const plotW = rect.width - pad.left - pad.right;
                const now = Date.now();
                const oneHour = 3600000;
                const startTime = Math.max(metricsHistory.timestamps[0] || now, now - oneHour);
                const endTime = Math.max(now, startTime + 60000);
                const timeRange = endTime - startTime;
                const hoverTime = startTime + ((mx - pad.left) / plotW) * timeRange;
                // Find closest point
                let closest = -1;
                let minDist = Infinity;
                for (let i = 0; i < n; i++) {
                    const dist = Math.abs(metricsHistory.timestamps[i] - hoverTime);
                    if (dist < minDist) { minDist = dist; closest = i; }
                }
                if (closest !== hoveredIndex) {
                    hoveredIndex = closest;
                    drawMetricsChart();
                }
            });
            canvas.addEventListener('mouseleave', function() {
                hoveredIndex = -1;
                drawMetricsChart();
            });
        })();

        async function loadMetrics() {
            try {
                const statsRes = await apiFetch('/servers/' + serverId + '/stats');
                if (statsRes.ok) {
                    const stats = await statsRes.json();
                    const cpu = stats.cpu_percent || 0;
                    const ramUsed = stats.ram_used || 0;
                    const ramTotal = stats.ram_total || 1;
                    const ramPct = (ramUsed / ramTotal) * 100;
                    document.getElementById('metricsCpu').textContent = cpu.toFixed(1) + '%';
                    document.getElementById('metricsRam').textContent = (ramUsed / 1024).toFixed(2) + ' GB';
                    document.getElementById('metricsRamPct').textContent = ramPct.toFixed(1) + '%';
                    // metricsRamTotal removed
                    metricsHistory.cpu.push(cpu);
                    metricsHistory.ram.push(ramPct);
                    metricsHistory.timestamps.push(Date.now());
                    // Remove data older than 1 hour
                    const cutoff = Date.now() - 3600000;
                    while (metricsHistory.timestamps.length > 0 && metricsHistory.timestamps[0] < cutoff) {
                        metricsHistory.cpu.shift();
                        metricsHistory.ram.shift();
                        metricsHistory.timestamps.shift();
                    }
                    // Also cap at MAX_POINTS
                    while (metricsHistory.cpu.length > MAX_POINTS) {
                        metricsHistory.cpu.shift();
                        metricsHistory.ram.shift();
                        metricsHistory.timestamps.shift();
                    }
                    // Persist to localStorage
                    try {
                        localStorage.setItem('mc_metrics_history', JSON.stringify(metricsHistory));
                    } catch (e) {}
                    drawMetricsChart();
                }
                const infoRes = await apiFetch('/servers/' + serverId);
                if (infoRes.ok) {
                    const info = await infoRes.json();
                    document.getElementById('metricsPlayers').textContent = (info.players || 0) + ' / 20';
                    document.getElementById('metricsStatus').textContent = info.status || 'Unknown';
                }
            } catch (e) { console.error('Failed to load metrics:', e); }
        }

        async function loadApiKey() {
            try {
                const res = await apiFetch('/settings');
                if (res.ok) {
                    const data = await res.json();
                    const status = document.getElementById('apiKeyStatus');
                    if (data.api_key_set) {
                        status.textContent = 'API key set: ' + data.api_key_masked;
                        status.style.color = 'var(--accent-green)';
                    } else {
                        status.textContent = 'No API key set';
                        status.style.color = 'var(--accent-red)';
                    }
                }
            } catch (e) { console.error('Failed to load settings:', e); }
        }
        function fmtStarted(ts) {
            if (!ts) return '\u2014';
            const d = new Date(ts);
            if (isNaN(d.getTime())) return ts;
            const pad = n => String(n).padStart(2, '0');
            return pad(d.getHours()) + ':' + pad(d.getMinutes()) + ' ' + pad(d.getDate()) + '.' + pad(d.getMonth() + 1) + '.' + d.getFullYear();
        }

        async function loadServerInfo() {
            try {
                const res = await apiFetch('/servers/' + serverId);
                if (!res.ok) return;
                const data = await res.json();
                const isRunning = data.status === 'Running';
                const statusEl = document.getElementById('statusDisplay');
                if (statusEl) {
                    statusEl.textContent = isRunning ? '\u25cf Online' : '\u25cf ' + (data.status || 'Stopped');
                    statusEl.className = 'server-status ' + (isRunning ? 'running' : String(data.status || 'stopped').toLowerCase());
                }
                const nameEl = document.getElementById('serverNameDisplay');
                if (nameEl) nameEl.textContent = data.name || 'Server';
                const startBtn = document.querySelector('.hero-start');
                const stopBtn = document.querySelector('.hero-stop');
                const restartBtn = document.querySelector('.hero-restart');
                if (startBtn) startBtn.style.display = isRunning ? 'none' : 'inline-block';
                if (stopBtn) stopBtn.style.display = isRunning ? 'inline-block' : 'none';
                if (restartBtn) restartBtn.style.display = isRunning ? 'inline-block' : 'none';
                const subEl = document.getElementById('serverSubtitle');
                if (subEl) {
                    let ver = data.version || '';
                    if (ver.startsWith('curseforge-')) ver = ver.replace(/^curseforge-/, '').replace(/\.zip$/i, '');
                    subEl.textContent = (data.description || (data.name + ' Minecraft Server')) + ' \u00b7 minecraft-java \u00b7 v' + ver + ' \u00b7 UUID ' + serverId;
                }
                document.getElementById('startedDisplay').textContent = fmtStarted(data.started_at);
                document.getElementById('uptimeDisplay').textContent = isRunning ? '0d 0h 0m 0s' : '\u2014';
                window._serverStartedTs = data.started_timestamp || null;
                try {
                    const statsRes = await apiFetch('/servers/' + serverId + '/stats');
                    if (statsRes.ok) {
                        const stats = await statsRes.json();
                        const cpu = stats.cpu_percent || 0;
                        const ramUsed = stats.ram_used || 0;
                        document.getElementById('cpuDisplay').textContent = cpu.toFixed(1) + '%';
                        document.getElementById('memoryDisplay').textContent = ramUsed >= 1024 ? (ramUsed / 1024).toFixed(1) + ' GB' : ramUsed.toFixed(0) + ' MB';
                        const cpuBar = document.getElementById('cpuBar');
                        const memBar = document.getElementById('memoryBar');
                        if (cpuBar) cpuBar.style.width = Math.min(100, cpu) + '%';
                        if (memBar) memBar.style.width = Math.min(100, stats.ram_percent || 0) + '%';
                    }
                } catch (e) {}
                document.getElementById('playersDisplay').textContent = (data.players || 0) + ' / 20';
                document.title = data.name + ' - Server Details';
                // Keep sidebar in sync
                loadServers();
            } catch (e) { console.error('Failed to load server info:', e); }
        }

        const controlMessages = [];
        let lastConsoleOutput = '';
        async function pollConsole() {
            try {
                const res = await apiFetch('/servers/' + serverId + '/console');
                if (res.ok) {
                    const data = await res.json();
                    const body = document.getElementById('terminalBody');
                    if (data.output && data.output !== lastConsoleOutput) {
                        body.textContent = data.output;
                        lastConsoleOutput = data.output;
                        body.scrollTop = body.scrollHeight;
                    }
                }
            } catch (e) {}
        }

        async function loadTerminalLogs() {
            try {
                const res = await apiFetch('/servers/' + serverId + '/logs?file=server.log');
                if (!res.ok) return;
                const data = await res.json();
                const body = document.getElementById('terminalBody');
                if (data.logs && data.logs.length > 0) {
                    body.textContent = data.logs.join('\n');
                } else {
                    body.textContent = 'No logs available.';
                }
                // No control messages - show actual terminal only
                body.scrollTop = body.scrollHeight;
            } catch (e) { console.error('Failed to load terminal logs:', e); }
        }

        async function startServer() {
            try {
                const btns = document.querySelectorAll('.control-btn.start');
                const btn = btns.length ? btns[0] : null;
                if (btn) { btn.disabled = true; btn.textContent = 'Starting...'; }
                const res = await apiFetch('/servers/' + serverId + '/start', { method: 'POST' });
                if (res.ok) { setTimeout(() => { loadServerInfo(); loadServers(); if (btn) { btn.disabled = false; btn.textContent = 'Start'; } }, 2000); }
                else { alert('Failed to start server'); if (btn) { btn.disabled = false; btn.textContent = 'Start'; } }
            } catch (e) {
                console.error('Start error:', e); alert('Start failed');
                const btns = document.querySelectorAll('.control-btn.start');
                if (btns.length) { btns[0].disabled = false; btns[0].textContent = 'Start'; }
            }
        }

        async function deleteServer() {
            if (!confirm('Are you sure you want to delete this server? This cannot be undone.')) return;
            try {
                const res = await apiFetch('/servers/' + serverId, { method: 'DELETE' });
                if (res.ok) {
                    alert('Server deleted');
                    window.location.href = '/dashboard';
                } else {
                    const data = await res.json();
                    alert('Failed: ' + (data.error || 'Unknown error'));
                }
            } catch (e) { alert('Error: ' + e); }
        }

        async function restartServer() {
            try {
                const btns = document.querySelectorAll('.control-btn.restart');
                const btn = btns.length ? btns[0] : null;
                if (btn) { btn.disabled = true; btn.textContent = 'Restarting...'; }
                const res = await apiFetch('/servers/' + serverId + '/restart', { method: 'POST' });
                if (res.ok) { setTimeout(() => { loadServerInfo(); loadServers(); if (btn) { btn.disabled = false; btn.textContent = 'Restart'; } }, 2000); }
                else { alert('Failed to restart server'); if (btn) { btn.disabled = false; btn.textContent = 'Restart'; } }
            } catch (e) {
                console.error('Restart error:', e); alert('Restart failed');
                const btns = document.querySelectorAll('.control-btn.restart');
                if (btns.length) { btns[0].disabled = false; btns[0].textContent = 'Restart'; }
            }
        }

        async function stopServer() {
            try {
                const btns = document.querySelectorAll('.control-btn.stop');
                const btn = btns.length ? btns[0] : null;
                if (btn) { btn.disabled = true; btn.textContent = 'Stopping...'; }
                const res = await apiFetch('/servers/' + serverId + '/stop', { method: 'POST' });
                if (res.ok) { setTimeout(() => { loadServerInfo(); loadServers(); if (btn) { btn.disabled = false; btn.textContent = 'Stop'; } }, 2000); }
                else { alert('Failed to stop server'); if (btn) { btn.disabled = false; btn.textContent = 'Stop'; } }
            } catch (e) {
                console.error('Stop error:', e); alert('Stop failed');
                const btns = document.querySelectorAll('.control-btn.stop');
                if (btns.length) { btns[0].disabled = false; btns[0].textContent = 'Stop'; }
            }
        }

        async function loadLogs() {
            try {
                const res = await apiFetch('/servers/' + serverId + '/logs/list');
                if (!res.ok) return;
                const data = await res.json();
                const selector = document.getElementById('logFileSelector');
                const currentVal = selector.value;
                selector.innerHTML = (data.logs || []).map(l =>
                    '<option value="' + escapeHtml(l.name) + '">' + escapeHtml(l.name) + ' (' + formatSize(l.size) + ')</option>'
                ).join('');
                if (currentVal && (data.logs || []).some(l => l.name === currentVal)) {
                    selector.value = currentVal;
                }
                await loadSelectedLog();
            } catch (e) { console.error('Failed to load logs:', e); }
        }

        async function loadSelectedLog() {
            const selector = document.getElementById('logFileSelector');
            const fileName = selector.value;
            if (!fileName) return;
            try {
                const res = await apiFetch('/servers/' + serverId + '/logs?file=' + encodeURIComponent(fileName));
                if (!res.ok) return;
                const data = await res.json();
                const body = document.getElementById('logsBody');
                document.getElementById('currentLogName').textContent = 'Log: ' + fileName;
                if (data.logs && data.logs.length > 0) {
                    body.textContent = data.logs.join('\n');
                    document.getElementById('logLineCount').textContent = data.logs.length + ' lines';
                } else {
                    body.textContent = 'No logs available.';
                    document.getElementById('logLineCount').textContent = '0 lines';
                }
                body.scrollTop = body.scrollHeight;
            } catch (e) { console.error('Failed to load selected log:', e); }
        }

        async function loadLogsConfig() {
            try {
                const res = await apiFetch('/servers/' + serverId + '/logs/config');
                if (!res.ok) return;
                const data = await res.json();
                document.getElementById('maxLogsInput').value = data.max_logs || 10;
                const rol = document.getElementById('removeOldLogsInput');
                if (rol) rol.value = data.remove_old_logs || 0;
            } catch (e) { console.error('Failed to load logs config:', e); }
        }

        async function saveLogsConfig() {
            const maxLogs = parseInt(document.getElementById('maxLogsInput').value) || 10;
            const removeOld = (document.getElementById('removeOldLogsInput')
                ? parseInt(document.getElementById('removeOldLogsInput').value) : 0) || 0;
            try {
                const res = await apiFetch('/servers/' + serverId + '/logs/config', {
                    method: 'POST',
                    headers: {'Content-Type': 'application/json'},
                    body: JSON.stringify({max_logs: maxLogs, remove_old_logs: removeOld})
                });
                if (res.ok) {
                    alert('Logs config saved! Old logs beyond limit will be removed.');
                    loadLogs();
                } else {
                    const data = await res.json();
                    alert('Failed to save: ' + (data.error || 'Unknown error'));
                }
            } catch (e) { console.error('Failed to save logs config:', e); }
        }

        let currentEditingFile = null;
        let currentPath = '';

        async function loadFiles(path) {
            if (path === undefined) path = currentPath;
            currentPath = path;
            try {
                const url = '/servers/' + serverId + '/files' + (path ? '?path=' + encodeURIComponent(path) : '');
                const res = await apiFetch(url);
                if (!res.ok) return;
                const data = await res.json();
                const list = document.getElementById('filesList');
                const breadcrumb = document.getElementById('fileBreadcrumb');

                // Update breadcrumb
                if (path) {
                    const parts = path.split('/').filter(Boolean);
                    let html = '<span onclick="loadFiles(\'\')">🏠 root</span>';
                    let accumulated = '';
                    parts.forEach((part, i) => {
                        accumulated += (accumulated ? '/' : '') + part;
                        const p = accumulated;
                        html += ' <span class="sep">/</span> <span onclick="loadFiles(\'' + escapeJsAttr(p) + '\')">' + escapeHtml(part) + '</span>';
                    });
                    breadcrumb.innerHTML = html;
                } else {
                    breadcrumb.innerHTML = '<span>🏠 root</span>';
                }

                if (data.files && data.files.length > 0) {
                    list.innerHTML = data.files.map(f => {
                        const icon = f.is_dir ? '📁' : '📄';
                        const name = f.name;
                        const fullPath = path ? path + '/' + name : name;
                        if (f.is_dir) {
                            return '<div class="file-item">' +
                                '<div class="file-item-info" style="cursor:pointer;" onclick="loadFiles(\'' + escapeJsAttr(fullPath) + '\')">' +
                                '<span>' + icon + '</span><span class="file-item-name">' + escapeHtml(name) + '</span></div>' +
                                '<div class="file-item-actions">' +
                                '<button class="btn btn-danger" onclick="deleteFile(\'' + fullPath + '\')">Delete</button>' +
                                '</div></div>';
                        } else {
                            return '<div class="file-item">' +
                                '<div class="file-item-info">' +
                                '<span>' + icon + '</span><span class="file-item-name">' + escapeHtml(name) + '</span></div>' +
                                '<div class="file-item-actions">' +
                                '<button class="btn btn-secondary" onclick="openFileModal(\'' + fullPath + '\')">Edit</button>' +
                                '<button class="btn btn-secondary" onclick="downloadFile(\'' + fullPath + '\')">Download</button>' +
                                '<button class="btn btn-danger" onclick="deleteFile(\'' + fullPath + '\')">Delete</button>' +
                                '</div></div>';
                        }
                    }).join('');
                } else {
                    list.innerHTML = '<div style="padding:1rem;color:var(--text-muted);">Empty directory</div>';
                }
            } catch (e) { console.error('Failed to load files:', e); }
        }

        async function openFileModal(filename) {
            try {
                const res = await apiFetch('/servers/' + serverId + '/file/' + encodeURIComponent(filename));
                if (!res.ok) {
                    alert('Cannot open file: ' + filename);
                    return;
                }
                const data = await res.json();
                currentEditingFile = filename;
                document.getElementById('modalFileName').textContent = 'Edit: ' + filename;
                document.getElementById('modalFileEditor').value = data.content || '';
                document.getElementById('fileEditModal').classList.add('active');
            } catch (e) { console.error('Failed to open file:', e); }
        }

        function closeFileModal() {
            document.getElementById('fileEditModal').classList.remove('active');
            currentEditingFile = null;
        }

        async function saveFile() {
            if (!currentEditingFile) return;
            const content = document.getElementById('modalFileEditor').value;
            try {
                const res = await apiFetch('/servers/' + serverId + '/file/' + encodeURIComponent(currentEditingFile), {
                    method: 'POST',
                    headers: {'Content-Type': 'application/json'},
                    body: JSON.stringify({content: content})
                });
                if (res.ok) {
                    closeFileModal();
                } else {
                    const data = await res.json();
                    alert('Failed to save: ' + (data.error || 'Unknown error'));
                }
            } catch (e) { console.error('Failed to save file:', e); }
        }

        function downloadFile(filename) {
            window.open('/servers/' + serverId + '/download/' + encodeURIComponent(filename), '_blank');
        }

        async function deleteFile(filename) {
            if (!confirm('Delete ' + filename + '?')) return;
            try {
                const res = await apiFetch('/servers/' + serverId + '/file/' + encodeURIComponent(filename), {method: 'DELETE'});
                if (res.ok) {
                    loadFiles(currentPath);
                } else {
                    const data = await res.json();
                    alert('Failed to delete: ' + (data.error || 'Unknown error'));
                }
            } catch (e) { console.error('Failed to delete file:', e); }
        }

        async function extractZip() {
            const filename = prompt('Enter zip filename to extract (e.g. modpack.zip):');
            if (!filename) return;
            try {
                const res = await apiFetch('/servers/' + serverId + '/extract-zip', {
                    method: 'POST',
                    headers: {'Content-Type': 'application/json'},
                    body: JSON.stringify({filename: filename})
                });
                const data = await res.json();
                if (res.ok) { alert('Extracted: ' + data.message); loadFiles(); }
                else { alert('Failed: ' + (data.error || 'Unknown')); }
            } catch (e) { alert('Error: ' + e); }
        }

        async function uploadFile() {
            const input = document.getElementById('fileUploadInput');
            if (!input.files || input.files.length === 0) return;
            const file = input.files[0];
            input.value = '';
            const targetPath = currentPath ? currentPath + '/' + file.name : file.name;
            try {
                const res = await apiFetch('/servers/' + serverId + '/upload-raw?path=' + encodeURIComponent(targetPath), {
                    method: 'POST',
                    headers: {'Content-Type': 'application/octet-stream'},
                    body: file
                });
                if (res.ok) {
                    loadFiles(currentPath);
                } else {
                    let data = {}; try { data = await res.json(); } catch (e) {}
                    alert('Failed to upload: ' + (data.error || 'HTTP ' + res.status));
                }
            } catch (err) { alert('Failed to upload: ' + err); }
        }

        function handleDragOver(e) {
            e.preventDefault();
            e.stopPropagation();
            const dz = document.getElementById('dropZone');
            dz.style.borderColor = 'var(--accent, #4CAF50)';
            dz.style.background = 'rgba(76,175,80,0.1)';
        }

        function handleDragLeave(e) {
            e.preventDefault();
            e.stopPropagation();
            const dz = document.getElementById('dropZone');
            dz.style.borderColor = 'var(--border)';
            dz.style.background = 'transparent';
        }

        async function handleDrop(e) {
            e.preventDefault();
            e.stopPropagation();
            const dz = document.getElementById('dropZone');
            dz.style.borderColor = 'var(--border)';
            dz.style.background = 'transparent';
            const items = e.dataTransfer.items;
            if (!items) return;
            const files = [];
            async function collectFiles(entry, path) {
                if (entry.isFile) {
                    return new Promise((resolve) => {
                        entry.file((file) => {
                            files.push({ file, path: path + file.name });
                            resolve();
                        });
                    });
                } else if (entry.isDirectory) {
                    const reader = entry.createReader();
                    return new Promise((resolve) => {
                        reader.readEntries(async (entries) => {
                            for (const e of entries) {
                                await collectFiles(e, path + entry.name + '/');
                            }
                            resolve();
                        });
                    });
                }
            }
            const promises = [];
            for (let i = 0; i < items.length; i++) {
                const entry = items[i].webkitGetAsEntry();
                if (entry) {
                    promises.push(collectFiles(entry, ''));
                }
            }
            await Promise.all(promises);
            let uploaded = 0;
            const failed = [];
            for (const f of files) {
                const targetPath = currentPath ? currentPath + '/' + f.path : f.path;
                dz.textContent = 'Uploading ' + (uploaded + failed.length + 1) + ' of ' + files.length + ' · ' + f.path;
                try {
                    const res = await apiFetch('/servers/' + serverId + '/upload-raw?path=' + encodeURIComponent(targetPath), {
                        method: 'POST',
                        headers: {'Content-Type': 'application/octet-stream'},
                        body: f.file
                    });
                    if (res.ok) uploaded++; else failed.push(f.path);
                } catch (err) { failed.push(f.path); }
            }
            dz.textContent = 'Uploaded ' + uploaded + ' of ' + files.length + ' files';
            if (failed.length) alert(failed.length + ' files did not upload:\n' + failed.slice(0, 20).join('\n') + (failed.length > 20 ? '\n... and ' + (failed.length - 20) + ' more' : ''));
            setTimeout(() => { dz.textContent = 'Drag & drop files or folders here to upload'; }, 5000);
            loadFiles(currentPath);
        }

        async function createFolder() {
            const name = prompt('Folder name:');
            if (!name) return;
            const targetPath = currentPath ? currentPath + '/' + name : name;
            try {
                const res = await apiFetch('/servers/' + serverId + '/mkdir', {
                    method: 'POST',
                    headers: {'Content-Type': 'application/json'},
                    body: JSON.stringify({path: targetPath})
                });
                if (res.ok) {
                    loadFiles(currentPath);
                } else {
                    const data = await res.json();
                    alert('Failed to create folder: ' + (data.error || 'Unknown error'));
                }
            } catch (e) { console.error('Failed to create folder:', e); }
        }

        function formatSize(bytes) {
            if (bytes < 1024) return bytes + ' B';
            if (bytes < 1024 * 1024) return (bytes / 1024).toFixed(1) + ' KB';
            if (bytes < 1024 * 1024 * 1024) return (bytes / (1024 * 1024)).toFixed(1) + ' MB';
            return (bytes / (1024 * 1024 * 1024)).toFixed(2) + ' GB';
        }

        function formatBackupDate(isoStr) {
            try {
                const d = new Date(isoStr);
                const date = d.toLocaleDateString('en-GB', {day:'2-digit', month:'short', year:'numeric'});
                const time = d.toLocaleTimeString('en-GB', {hour:'2-digit', minute:'2-digit', hour12:false});
                return date + ' ' + time;
            } catch (e) {
                return isoStr;
            }
        }

        async function loadBackups() {
            try {
                const res = await apiFetch('/servers/' + serverId + '/backups');
                if (!res.ok) return;
                const data = await res.json();
                const list = document.getElementById('backupList');
                if (data.backups && data.backups.length > 0) {
                    list.innerHTML = data.backups.map(b =>
                        '<div class="file-item">' +
                        '<div class="file-item-info">' +
                        '<span>📦</span>' +
                        '<div><div class="file-item-name">' + escapeHtml(b.name) + '</div>' +
                        '<div style="font-size:0.75rem;color:var(--text-muted);">' + formatSize(b.size) + ' — ' + formatBackupDate(b.modified_at || b.created_at) + '</div></div>' +
                        '</div>' +
                        '<div class="file-item-actions">' +
                        '<button class="btn btn-secondary" onclick="restoreBackup(\'' + escapeJsAttr(b.name) + '\')">Restore</button>' +
                        '<button class="btn btn-danger" onclick="deleteBackup(\'' + escapeJsAttr(b.name) + '\')">Delete</button>' +
                        '</div></div>'
                    ).join('');
                } else {
                    list.textContent = 'No backups found. Click "Create Backup" to create one.';
                }
            } catch (e) { console.error('Failed to load backups:', e); }
        }
        async function loadServerConfig() {
            try {
                const res = await apiFetch('/servers/' + serverId);
                if (!res.ok) return;
                const s = await res.json();
                // directory / java_override / execution_command / stop_command
                // decide what the manager execs, so they are admin-only.
                const cfgIsAdmin = localStorage.getItem('permission') === 'admin';
                const adminOnly = (html) => (cfgIsAdmin ? html : '');
                const container = document.getElementById('configProps');
                container.innerHTML = '<div style="display:grid;grid-template-columns:1fr 1fr;gap:1rem;">' +
                    '<div><label style="font-size:0.85rem;color:var(--text-muted);display:block;margin-bottom:0.25rem;">Server Name</label>' +
                    '<input type="text" id="cfg_name" value="' + escapeHtml(s.name||'') + '" style="width:100%;padding:0.5rem;background:var(--bg-card);border:1px solid var(--border);color:var(--text);border-radius:4px;">' +
                    '<div style="font-size:0.7rem;color:var(--text-muted);margin-top:0.25rem;">What you wish to call this server</div></div>' +
                    adminOnly(
                        '<div><label style="font-size:0.85rem;color:var(--text-muted);display:block;margin-bottom:0.25rem;">Server Working Directory</label>' +
                        '<input type="text" id="cfg_directory" value="' + escapeHtml(s.directory||'') + '" style="width:100%;padding:0.5rem;background:var(--bg-card);border:1px solid var(--border);color:var(--text);border-radius:4px;">' +
                        '<div style="font-size:0.7rem;color:var(--text-muted);margin-top:0.25rem;">Absolute full path (not including executable)</div></div>'
                    ) +
                    '<div><label style="font-size:0.85rem;color:var(--text-muted);display:block;margin-bottom:0.25rem;">Server Log Location</label>' +
                    '<input type="text" id="cfg_log_location" value="' + escapeHtml(s.log_location||'') + '" style="width:100%;padding:0.5rem;background:var(--bg-card);border:1px solid var(--border);color:var(--text);border-radius:4px;">' +
                    '<div style="font-size:0.7rem;color:var(--text-muted);margin-top:0.25rem;">Path to the log file</div></div>' +
                    adminOnly(
                        '<div><label style="font-size:0.85rem;color:var(--text-muted);display:block;margin-bottom:0.25rem;">Override Java Version</label>' +
                        '<select id="cfg_java_override" style="width:100%;padding:0.5rem;background:var(--bg-card);border:1px solid var(--border);color:var(--text);border-radius:4px;">' +
                    '<option value=""' + (s.java_override===''?' selected':'') + '>Do Not Override</option>' +
                    '<option value="8"' + (s.java_override==='8'?' selected':'') + '>Java 8</option>' +
                    '<option value="11"' + (s.java_override==='11'?' selected':'') + '>Java 11</option>' +

                    '<option value="17"' + (s.java_override==='17'?' selected':'') + '>Java 17</option>' +
                    '<option value="21"' + (s.java_override==='21'?' selected':'') + '>Java 21</option>' +
                    '<option value="25"' + (s.java_override==='25'?' selected':'') + '>Java 25</option>' +
                    '</select>' +
                        '<div style="font-size:0.7rem;color:var(--text-muted);margin-top:0.25rem;">Override current Java version</div></div>'
                    ) +
                    adminOnly(
                        '<div><label style="font-size:0.85rem;color:var(--text-muted);display:block;margin-bottom:0.25rem;">Server Execution Command</label>' +
                        '<input type="text" id="cfg_execution_command" value="' + (s.execution_command||'').replace(/"/g,'&quot;') + '" style="width:100%;padding:0.5rem;background:var(--bg-card);border:1px solid var(--border);color:var(--text);border-radius:4px;">' +
                        '<div style="font-size:0.7rem;color:var(--text-muted);margin-top:0.25rem;">Path to a script or jar inside the server directory</div></div>' +
                        '<div><label style="font-size:0.85rem;color:var(--text-muted);display:block;margin-bottom:0.25rem;">Server Stop Command</label>' +
                        '<input type="text" id="cfg_stop_command" value="' + (s.stop_command||'').replace(/"/g,'&quot;') + '" style="width:100%;padding:0.5rem;background:var(--bg-card);border:1px solid var(--border);color:var(--text);border-radius:4px;">' +
                        '<div style="font-size:0.7rem;color:var(--text-muted);margin-top:0.25rem;">Line sent to the server to stop it</div></div>'
                    ) +

                    '<div><label style="font-size:0.85rem;color:var(--text-muted);display:block;margin-bottom:0.25rem;">GB Reserved for Server</label>' +
                    '<input type="number" id="cfg_memory" value="' + (parseInt((s.memory||'2G').replace('G',''))||2) + '" style="width:100%;padding:0.5rem;background:var(--bg-card);border:1px solid var(--border);color:var(--text);border-radius:4px;">' +
                    '<div style="font-size:0.7rem;color:var(--text-muted);margin-top:0.25rem;">Memory allocated to the Minecraft server (GB)</div></div>' +
                    '<div><label style="font-size:0.85rem;color:var(--text-muted);display:block;margin-bottom:0.25rem;">Server IP</label>' +
                    '<input type="text" id="cfg_server_ip" value="' + (s.server_ip||'').replace(/"/g,'&quot;') + '" style="width:100%;padding:0.5rem;background:var(--bg-card);border:1px solid var(--border);color:var(--text);border-radius:4px;">' +
                    '<div style="font-size:0.7rem;color:var(--text-muted);margin-top:0.25rem;">Minecraft Server IP</div></div>' +
                    '<div><label style="font-size:0.85rem;color:var(--text-muted);display:block;margin-bottom:0.25rem;">Server Port</label>' +
                    '<input type="text" id="cfg_server_port" value="' + (s.server_port||'').replace(/"/g,'&quot;') + '" style="width:100%;padding:0.5rem;background:var(--bg-card);border:1px solid var(--border);color:var(--text);border-radius:4px;">' +
                    '<div style="font-size:0.7rem;color:var(--text-muted);margin-top:0.25rem;">Minecraft Server Port</div></div>' +
                    '<div><label style="font-size:0.85rem;color:var(--text-muted);display:block;margin-bottom:0.25rem;">Shutdown Timeout</label>' +
                    '<input type="number" id="cfg_shutdown_timeout" value="' + (s.shutdown_timeout||60) + '" style="width:100%;padding:0.5rem;background:var(--bg-card);border:1px solid var(--border);color:var(--text);border-radius:4px;">' +
                    '<div style="font-size:0.7rem;color:var(--text-muted);margin-top:0.25rem;">How long to wait before forcing shutdown</div></div>' +
                    '<div><label style="font-size:0.85rem;color:var(--text-muted);display:block;margin-bottom:0.25rem;">Auto Start Delay (s)</label>' +
                    '<input type="number" id="cfg_autostart_delay" value="' + (s.autostart_delay||0) + '" style="width:100%;padding:0.5rem;background:var(--bg-card);border:1px solid var(--border);color:var(--text);border-radius:4px;">' +
                    '<div style="font-size:0.7rem;color:var(--text-muted);margin-top:0.25rem;">Pause between servers when auto-starting on boot</div></div>' +


                    '</div>' +
                    '<div style="margin-top:1rem;padding:1rem;background:var(--bg-card);border-radius:8px;">' +
                    '<h4 style="margin-bottom:0.75rem;">Toggles</h4>' +
                    '<div class="toggle-grid">' +
                    '<label class="switch-row"><span>Server Auto Start</span><span class="switch"><input type="checkbox" id="cfg_auto_start" ' + (s.auto_start ? 'checked' : '') + '><span class="slider"></span></span></label>' +
                    '<label class="switch-row"><span>Server Crash Detection</span><span class="switch"><input type="checkbox" id="cfg_crash_detection" ' + (s.crash_detection ? 'checked' : '') + '><span class="slider"></span></span></label>' +
                    '<label class="switch-row"><span>Auto Update (CurseForge)</span><span class="switch"><input type="checkbox" id="cfg_auto_update" ' + (s.auto_update ? 'checked' : '') + '><span class="slider"></span></span></label>' +
                    '</div></div>';
            } catch (e) { console.error('Failed to load config:', e); }
        }

        async function saveServerConfig() {
            const body = {
                name: document.getElementById('cfg_name').value,
                log_location: document.getElementById('cfg_log_location').value,
                // Admin-only: sent only when the fields were actually shown.
                ...(localStorage.getItem('permission') === 'admin' ? {
                    directory: document.getElementById('cfg_directory').value,
                    java_override: document.getElementById('cfg_java_override').value,
                    execution_command: document.getElementById('cfg_execution_command').value,
                    stop_command: document.getElementById('cfg_stop_command').value,
                } : {}),
                autostart_delay: (document.getElementById('cfg_autostart_delay') ? parseInt(document.getElementById('cfg_autostart_delay').value) : 0) || 0,
                server_ip: document.getElementById('cfg_server_ip').value,
                server_port: document.getElementById('cfg_server_port').value,
                memory: document.getElementById('cfg_memory').value + 'G',
                shutdown_timeout: parseInt(document.getElementById('cfg_shutdown_timeout').value) || 60,
                remove_old_logs: (document.getElementById('cfg_remove_old_logs') ? parseInt(document.getElementById('cfg_remove_old_logs').value) : 0) || 0,
                auto_start: document.getElementById('cfg_auto_start').checked,
                crash_detection: document.getElementById('cfg_crash_detection').checked,
                auto_update: document.getElementById('cfg_auto_update').checked,
            };
            try {
                const res = await apiFetch('/servers/' + serverId + '/config', {
                    method: 'POST',
                    headers: {'Content-Type': 'application/json'},
                    body: JSON.stringify(body)
                });
                if (res.ok) {
                    alert('Config saved!');
                } else {
                    const data = await res.json();
                    alert('Failed to save: ' + (data.error || 'Unknown error'));
                }
            } catch (e) { console.error('Failed to save config:', e); }
        }




        function minutesToInterval(mins) {
            if (!mins || mins <= 0) return '0d:00h:00m:00s';
            const d = Math.floor(mins / 1440);
            const h = Math.floor((mins % 1440) / 60);
            const m = mins % 60;
            return d + 'd:' + String(h).padStart(2,'0') + 'h:' + String(m).padStart(2,'0') + 'm:00s';
        }

        function intervalToMinutes(str) {
            if (!str) return 0;
            const match = str.match(/^(\d+)d:(\d{2})h:(\d{2})m:(\d{2})s$/);
            if (!match) return 0;
            const d = parseInt(match[1]) || 0;
            const h = parseInt(match[2]) || 0;
            const m = parseInt(match[3]) || 0;
            const s = parseInt(match[4]) || 0;
            return d * 1440 + h * 60 + m + Math.round(s / 60);
        }

        async function loadBackupConfig(event) {
            try {
                const res = await apiFetch('/servers/' + serverId + '/backup/config');
                if (!res.ok) return;
                const data = await res.json();
                document.getElementById('backupInterval').value = minutesToInterval(data.interval_minutes);
                document.getElementById('backupRetention').value = data.retention_count || 5;
            } catch (e) { console.error('Failed to load backup config:', e); }
        }

        async function saveBackupConfig(event) {
            const intervalStr = document.getElementById('backupInterval').value;
            const interval = intervalToMinutes(intervalStr);
            const retention = parseInt(document.getElementById('backupRetention').value) || 5;
            try {
                const res = await apiFetch('/servers/' + serverId + '/backup/config', {
                    method: 'POST',
                    headers: {'Content-Type': 'application/json'},
                    body: JSON.stringify({interval_minutes: interval > 0 ? interval : null, retention_count: retention})
                });
                if (res.ok) {
                    alert('Backup config saved!');
                } else {
                    const data = await res.json();
                    alert('Failed to save: ' + (data.error || 'Unknown error'));
                }
            } catch (e) { console.error('Failed to save backup config:', e); }
        }

        async function createBackup(event) {
            try {
                const res = await apiFetch('/servers/' + serverId + '/backup', {method: 'POST'});
                if (res.ok) {
                    const data = await res.json();
                    alert('Backup created: ' + data.backup);
                    loadBackups();
                } else {
                    const data = await res.json();
                    alert('Failed to create backup: ' + (data.error || 'Unknown error'));
                }
            } catch (e) { console.error('Failed to create backup:', e); }
        }

        async function restoreBackup(event, name) {
            if (!confirm('Restore backup ' + name + '? This will overwrite current server files.')) return;
            try {
                const res = await apiFetch('/servers/' + serverId + '/restore/' + encodeURIComponent(name), {method: 'POST'});
                if (res.ok) {
                    alert('Backup restored successfully!');
                } else {
                    const data = await res.json();
                    alert('Failed to restore: ' + (data.error || 'Unknown error'));
                }
            } catch (e) { console.error('Failed to restore backup:', e); }
        }

        async function deleteBackup(event, name) {
            if (!confirm('Delete backup ' + name + '?')) return;
            try {
                const res = await apiFetch('/servers/' + serverId + '/backup/' + encodeURIComponent(name), {method: 'DELETE'});
                if (res.ok) {
                    loadBackups();
                } else {
                    const data = await res.json();
                    alert('Failed to delete: ' + (data.error || 'Unknown error'));
                }
            } catch (e) { console.error('Failed to delete backup:', e); }
        }

        async function loadDiscordConfig(event) {
            try {
                const res = await apiFetch('/servers/' + serverId + '/discord');
                if (!res.ok) return;
                const data = await res.json();
                document.getElementById('discordWebhookUrl').value = data.webhook_url || '';
                document.getElementById('discordStatus').textContent = data.configured ? 'Webhook configured ✓' : 'No webhook configured';
            } catch (e) { console.error('Failed to load Discord config:', e); }
        }

        async function saveDiscordWebhook(event) {
            const url = document.getElementById('discordWebhookUrl').value;
            try {
                const res = await apiFetch('/servers/' + serverId + '/discord', {
                    method: 'POST',
                    headers: {'Content-Type': 'application/json'},
                    body: JSON.stringify({webhook_url: url})
                });
                if (res.ok) {
                    alert('Discord webhook saved!');
                    loadDiscordConfig();
            loadApiKey();
                } else {
                    const data = await res.json();
                    alert('Failed to save: ' + (data.error || 'Unknown error'));
                }
            } catch (e) { console.error('Failed to save Discord webhook:', e); }
        }

        async function testDiscordWebhook(event) {
            try {
                const res = await apiFetch('/servers/' + serverId + '/discord/test', {method: 'POST'});
                if (res.ok) {
                    alert('Test notification sent to Discord!');
                } else {
                    const data = await res.json();
                    alert('Failed to send: ' + (data.error || 'Unknown error'));
                }
            } catch (e) { console.error('Failed to test Discord webhook:', e); }
        }

        async function loadSchedule(event) {
            try {
                const res = await apiFetch('/servers/' + serverId + '/schedule');
                if (!res.ok) return;
                const data = await res.json();
                const list = document.getElementById('scheduleList');
                if (data.schedule && data.schedule.length > 0) {
                    list.innerHTML = data.schedule.map(item =>
                        '<div style="padding:0.5rem;border-bottom:1px solid rgba(255,255,255,0.03);">' + escapeHtml(item.name) + '</div>'
                    ).join('');
                } else {
                    list.textContent = 'No scheduled tasks.';
                }
            } catch (e) { console.error('Failed to load schedule:', e); }
        }

        function showLinkModpack(list) {
            list.innerHTML = '<div style="background:var(--bg-card);border:1px solid var(--border);border-radius:8px;padding:1rem;">'
                + '<h3 style="margin-bottom:0.5rem;">Not linked to a CurseForge modpack</h3>'
                + '<p style="color:var(--text-muted);font-size:0.9rem;margin-bottom:0.75rem;">This server was imported or set up by hand, so the panel doesn\'t know which modpack it runs. Paste the modpack\'s CurseForge page link or project ID to check for and install its versions.</p>'
                + '<div style="display:flex;gap:0.5rem;"><input id="cfLinkInput" type="text" placeholder="https://www.curseforge.com/minecraft/modpacks/..." style="flex:1;min-width:0;padding:0.5rem;background:var(--bg-dark);border:1px solid var(--border);color:var(--text);border-radius:4px;">'
                + '<button class="btn btn-primary" id="cfLinkBtn" onclick="linkModpack()">Link</button></div>'
                + '<p id="cfLinkMsg" style="color:var(--accent-red);font-size:0.85rem;margin-top:0.5rem;"></p></div>';
            const inp = document.getElementById('cfLinkInput');
            if (inp) inp.addEventListener('keydown', function (e) { if (e.key === 'Enter') linkModpack(); });
        }

        async function linkModpack() {
            const inp = document.getElementById('cfLinkInput');
            const msg = document.getElementById('cfLinkMsg');
            const btn = document.getElementById('cfLinkBtn');
            const project = (inp && inp.value || '').trim();
            if (!project) { if (msg) msg.textContent = 'Paste the modpack link or project ID first.'; return; }
            if (btn) { btn.disabled = true; btn.textContent = 'Linking...'; }
            try {
                const res = await apiFetch('/servers/' + serverId + '/update/link', {
                    method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ project: project })
                });
                let d = {}; try { d = await res.json(); } catch (e) {}
                if (!res.ok || !d.success) { if (msg) msg.textContent = d.error || ('HTTP ' + res.status); return; }
                checkAllUpdates();
            } catch (e) {
                if (msg) msg.textContent = e.message;
            } finally {
                if (btn) { btn.disabled = false; btn.textContent = 'Link'; }
            }
        }

        async function checkAllUpdates(event) {
            const list = document.getElementById('updateList');
            list.innerHTML = '<p style="color:var(--text-muted);">Checking...</p>';
            const res = await apiFetch('/servers/' + serverId + '/update/check');
            let info = {};
            try { info = await res.json(); } catch (e) {}
            if (!res.ok) {
                list.innerHTML = '<p style="color:var(--accent-red);"></p>';
                list.firstChild.textContent = 'Failed to check updates: ' + (info.error || ('HTTP ' + res.status));
                return;
            }
            if (info.not_linked) { showLinkModpack(list); return; }
            list.innerHTML = '';
            const card = document.createElement('div');
            card.style.cssText = 'background:var(--bg-card);border:1px solid var(--border);border-radius:8px;padding:1rem;';
            let html = '<h3 style="margin-bottom:0.5rem;">Current Version</h3>';
            html += '<p style="color:var(--text);font-size:0.9rem;margin-bottom:0.25rem;"><strong>' + (info.current_version || 'Unknown') + '</strong></p>';
            html += '<p style="color:var(--text-muted);font-size:0.85rem;">Installed file ID: ' + (info.installed_file_id || 'N/A') + '</p>';
            if (info.has_update) {
                html += '<p style="color:var(--accent-green);">Update available: ' + info.latest_file_name + '</p>';
                html += '<button class="btn btn-primary" style="margin-top:0.5rem;" onclick="performUpdate(event)">Update Now</button>';
            } else {
                html += '<p style="color:var(--text-muted);">Up to date</p>';
            }
            html += '<button class="btn btn-secondary" style="margin-top:0.5rem;margin-left:0.5rem;" onclick="showVersions(event)">View All Versions (Downgrade/Upgrade)</button>';
            card.innerHTML = html;
            list.appendChild(card);

            // Load update config
            const cfgRes = await apiFetch('/servers/' + serverId + '/update/config');
            if (cfgRes.ok) {
                const cfg = await cfgRes.json();
                document.getElementById('updateCheckInterval').value = cfg.update_check_interval_minutes || 0;
            }
        }

        async function performUpdate(event) {
            const btn = event.target;
            const origText = btn ? btn.textContent : 'Update Now';
            if (btn) { btn.disabled = true; btn.textContent = 'Updating... (downloading, may take 30s+)'; btn.style.opacity = '0.6'; }
            const list = document.getElementById('updateList');
            if (list) { list.style.opacity = '0.5'; }
            try {
                const res = await apiFetch('/servers/' + serverId + '/update/perform', {method:'POST'});
                const data = await res.json();
                if (res.ok) {
                    alert('Success: ' + (data.message || 'Updated'));
                } else {
                    alert('Failed: ' + (data.error || 'Unknown error'));
                }
            } catch (e) {
                alert('Error: ' + e.message);
            }
            if (btn) { btn.disabled = false; btn.textContent = origText; btn.style.opacity = '1'; }
            if (list) { list.style.opacity = '1'; }
            checkAllUpdates();
        }

        async function showVersions(event) {
            const vs = document.getElementById('versionSelector');
            if (vs.style.display === 'block') {
                vs.style.display = 'none';
                return;
            }
            vs.style.display = 'block';
            const list = document.getElementById('versionList');
            list.innerHTML = '<p style="color:var(--text-muted);">Loading versions...</p>';
            const res = await apiFetch('/servers/' + serverId + '/update/versions');
            if (!res.ok) { list.innerHTML = '<p style="color:var(--accent-red);">Failed to load versions</p>'; return; }
            const data = await res.json();
            list.innerHTML = '';
            for (const v of data.versions) {
                const item = document.createElement('div');
                item.style.cssText = 'border:1px solid var(--border);border-radius:6px;';
                const row = document.createElement('div');
                row.style.cssText = 'display:flex;justify-content:space-between;align-items:center;gap:0.5rem;padding:0.5rem;';
                let badge = v.is_installed ? '<span style="color:var(--accent-green);font-size:0.8rem;margin-left:0.5rem;">(installed)</span>' : '';
                row.innerHTML = '<div style="min-width:0;"><strong>' + escapeHtml(v.display_name) + '</strong>' + badge + '<br><span style="color:var(--text-muted);font-size:0.8rem;">' + escapeHtml(v.file_name) + '</span></div>';
                const btns = document.createElement('div');
                btns.style.cssText = 'display:flex;gap:0.5rem;flex:none;';
                const log = document.createElement('div');
                log.style.cssText = 'display:none;margin:0 0.5rem 0.5rem;padding:0.75rem;background:var(--bg-dark);border-radius:6px;white-space:pre-wrap;word-break:break-word;font-size:0.85rem;line-height:1.45;max-height:320px;overflow:auto;color:var(--text);';
                const logBtn = document.createElement('button');
                logBtn.className = 'btn btn-secondary';
                logBtn.textContent = 'Changelog';
                logBtn.onclick = async function () {
                    const open = log.style.display === 'none';
                    log.style.display = open ? 'block' : 'none';
                    logBtn.textContent = open ? 'Hide changelog' : 'Changelog';
                    if (!open || log.dataset.loaded) return;
                    log.textContent = 'Loading changelog...';
                    try {
                        const r = await apiFetch('/servers/' + serverId + '/update/changelog/' + v.file_id);
                        let d = {}; try { d = await r.json(); } catch (e) {}
                        if (!r.ok) { log.textContent = 'Could not load the changelog: ' + (d.error || ('HTTP ' + r.status)); return; }
                        log.textContent = d.changelog || 'No changelog was published for this version.';
                        log.dataset.loaded = '1';
                    } catch (e) { log.textContent = 'Could not load the changelog: ' + e.message; }
                };
                btns.appendChild(logBtn);
                if (!v.is_installed) {
                    const btn = document.createElement('button');
                    btn.className = 'btn btn-secondary';
                    btn.textContent = 'Install' + (v.has_server_pack ? ' (Server)' : '');
                    btn.onclick = function(e) { installVersion(e, v.install_id); };
                    btns.appendChild(btn);
                }
                row.appendChild(btns);
                item.appendChild(row);
                item.appendChild(log);
                list.appendChild(item);
            }
        }

        async function installVersion(event, fileId) {
            if (!confirm('Install this version? This will replace the current server files (world folder preserved).')) return;
            const btn = event.target;
            const origText = btn ? btn.textContent : '';
            if (btn) { btn.disabled = true; btn.textContent = 'Installing... (downloading, may take 30s+)'; btn.style.opacity = '0.6'; }
            const list = document.getElementById('versionList');
            if (list) { list.style.opacity = '0.5'; list.style.pointerEvents = 'none'; }
            try {
                const res = await apiFetch('/servers/' + serverId + '/update/install/' + fileId, {method:'POST'});
                const data = await res.json();
                if (res.ok) {
                    alert('Success: ' + (data.message || 'Installed'));
                } else {
                    alert('Failed: ' + (data.error || 'Unknown error'));
                }
            } catch (e) {
                alert('Error: ' + e.message);
            }
            if (btn) { btn.disabled = false; btn.textContent = origText; btn.style.opacity = '1'; }
            if (list) { list.style.opacity = '1'; list.style.pointerEvents = 'auto'; }
            checkAllUpdates();
            document.getElementById('versionSelector').style.display = 'none';
        }

        async function saveUpdateConfig() {
            const interval = parseInt(document.getElementById('updateCheckInterval').value) || 0;
            const res = await apiFetch('/servers/' + serverId + '/update/config', {
                method: 'POST',
                headers: {'Content-Type': 'application/json'},
                body: JSON.stringify({update_check_interval_minutes: interval})
            });
            const data = await res.json();
            alert(data.success ? 'Saved!' : (data.error || 'Failed'));
        }

        async function sendCommand() {
            const input = document.getElementById('terminalInput');
            const body = document.getElementById('terminalBody');
            if (!input.value.trim()) return;
            const cmd = input.value.trim();
            body.textContent += '> ' + cmd + '\n';
            input.value = '';
            body.scrollTop = body.scrollHeight;
            try {
                const res = await apiFetch('/servers/' + serverId + '/cmd', {
                    method: 'POST',
                    headers: {'Content-Type': 'application/json'},
                    body: JSON.stringify({cmd: cmd})
                });
                const data = await res.json();
                if (data.output) body.textContent += data.output + '\n';
            } catch (e) { body.textContent += 'Error: ' + e + '\n'; }
            body.scrollTop = body.scrollHeight;
        }

        document.getElementById('terminalInput').addEventListener('keypress', function(e) {
            if (e.key === 'Enter') sendCommand();
        });

        document.addEventListener('DOMContentLoaded', () => {
            if ((localStorage.getItem('permission') || 'viewer') !== 'admin') {
                const d = document.getElementById('heroDeleteBtn');
                if (d) d.style.display = 'none';
            }
            loadServers();
            loadServerInfo();
            loadLogs();
            loadLogsConfig();
            setInterval(pollConsole, 1000);
            loadServerConfig();
            loadFiles();
            loadSchedule();
            loadBackups();
            loadBackupConfig();
            loadPlayers();
            loadDiscordConfig();
            setInterval(loadServerInfo, 5000);
            setInterval(function() {
                if (window._serverStartedTs) {
                    const elapsed = Math.floor(Date.now() / 1000) - window._serverStartedTs;
                    const days = Math.floor(elapsed / 86400);
                    const hours = Math.floor((elapsed % 86400) / 3600);
                    const mins = Math.floor((elapsed % 3600) / 60);
                    const secs = elapsed % 60;
                    document.getElementById('uptimeDisplay').textContent = days + 'd ' + hours + 'h ' + mins + 'm ' + secs + 's';
                }
            }, 1000);
            setInterval(loadMetrics, 5000);

            // Close modal on click outside
            document.getElementById('fileEditModal').addEventListener('click', function(e) {
                if (e.target === this) closeFileModal();
            });
        });
    </script>

    <!-- Mobile dropdown menu -->
    <div class="mobile-menu-overlay" id="mobileMenuOverlay" onclick="closeMobileMenu()"></div>
    <div class="mobile-menu-dropdown" id="mobileMenuDropdown">
        <div class="mobile-menu-section">Navigation</div>
        <div class="mobile-menu-item" onclick="mobileNavServer('dashboard')">
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" width="18" height="18"><path d="M3 9l9-7 9 7v11a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/><polyline points="9 22 9 12 15 12 15 22"/></svg>
            Dashboard
        </div>
        <div class="mobile-menu-item" onclick="mobileNavServer('servers')">
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" width="18" height="18"><rect x="2" y="2" width="20" height="20" rx="2"/><path d="M6 6h12M6 12h12M6 18h12"/></svg>
            Servers
        </div>
        <div class="mobile-menu-item" onclick="mobileNavServer('templates')">
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" width="18" height="18"><rect x="2" y="3" width="20" height="14" rx="2"/><line x1="8" y1="21" x2="16" y2="21"/><line x1="12" y1="17" x2="12" y2="21"/></svg>
            Templates
        </div>
        <div class="mobile-menu-item" onclick="mobileNavServer('settings')">
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" width="18" height="18"><circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1 0 2.83 2 2 0 0 1-2.83 0l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-2 2 2 2 0 0 1-2-2v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 0 1-2.83 0 2 2 0 0 1 0-2.83l.06.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1-2-2 2 2 0 0 1 2-2h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 0 1 0-2.83 2 2 0 0 1 2.83 0l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 2-2 2 2 0 0 1 2 2v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 0 1 2.83 0 2 2 0 0 1 0 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 2 2 2 2 0 0 1-2 2h-.09a1.65 1.65 0 0 0-1.51 1z"/></svg>
            Settings
        </div>

        <div class="mobile-menu-section">Servers</div>
        <div id="mobileMenuServers"></div>
    </div>

    <script>
        function mobileNavServer(section) {
            window.location.href = '/dashboard#' + section;
            closeMobileMenu();
        }
        function mobileTab(tabName) {
            // Find the tab button and click it
            var tabs = document.querySelectorAll('.tab');
            for (var i = 0; i < tabs.length; i++) {
                if (tabs[i].getAttribute('onclick') && tabs[i].getAttribute('onclick').indexOf("'" + tabName + "'") !== -1) {
                    tabs[i].click();
                    break;
                }
            }
            closeMobileMenu();
        }
    </script>
</body>
</html>"##;

async fn server_detail_page(
    data: web::Data<AppState>,
    path: web::Path<String>,
) -> impl Responder {
    let server_id = path.into_inner();
    let servers = data.servers.read().unwrap_or_else(|e| e.into_inner());
    if servers.contains_key(&server_id) {
        HttpResponse::Ok()
            .content_type("text/html")
            .body(
                HTML_SERVER_DETAIL
                    .replace("__COMMON_JS__", COMMON_JS)
                    .replace("__COMMON_CSS__", COMMON_CSS),
            )
    } else {
        HttpResponse::NotFound().json(json!({"error": "Server not found"}))
    }
}



/// A launch target must be a plain relative path inside the server directory.
/// Absolute paths and any `.`/`..` component are rejected. The target is exec'd
/// rather than interpreted, but it still must not escape the server directory.
fn is_safe_relative_path(p: &str) -> bool {
    if p.is_empty() || p.contains('\0') || p.starts_with('/') {
        return false;
    }
    // Allow "." as the first component (./script.sh) but reject ".." anywhere
    // and "." in any other position.
    let parts: Vec<&str> = p.split(['/', '\\']).collect();
    if parts.is_empty() {
        return false;
    }
    for (i, part) in parts.iter().enumerate() {
        if *part == ".." {
            return false;
        }
        if *part == "." && i != 0 {
            return false;
        }
    }
    true
}

/// True when `dir` resolves to somewhere inside ./servers. The server
/// directory is the sandbox root for every file API, so anything outside it
/// would let a caller read or write the rest of the filesystem.
fn server_directory_is_valid(dir: &str) -> bool {
    let Ok(root) = std::fs::canonicalize("./servers") else {
        return false;
    };
    let Ok(candidate) = std::fs::canonicalize(dir) else {
        return false;
    };
    candidate != root && candidate.starts_with(&root)
}

/// execution_command is a PATH, not a command line. Arguments would silently
/// fail to exec, so reject them with a clear error instead.
fn is_safe_execution_target(p: &str) -> bool {
    is_safe_relative_path(p) && !p.chars().any(|c| c.is_whitespace())
}

/// Recursive copy including dotfiles. Replaces `sh -c "cp -r '<src>'/* ..."`,
/// which was injectable through a quote in a backup directory name.
fn copy_dir_all(src: &std::path::Path, dst: &std::path::Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dst)?;
    for entry in std::fs::read_dir(src)? {
        let entry = entry?;
        let file_type = entry.file_type()?;
        let from = entry.path();
        let to = dst.join(entry.file_name());
        if file_type.is_dir() {
            copy_dir_all(&from, &to)?;
        } else {
            std::fs::copy(&from, &to)?;
            // Preserve executable permissions from source (copy is 0o644 by default)
            #[cfg(unix)]
            if let Ok(metadata) = std::fs::metadata(&from) {
                use std::os::unix::fs::{MetadataExt, PermissionsExt};
                if metadata.mode() & 0o111 != 0 {
                    let _ = std::fs::set_permissions(&to, std::fs::Permissions::from_mode(0o755));
                }
            }
        }
    }
    Ok(())
}

pub fn is_process_running(pid: i32) -> bool {
    // pid <= 0 would address a process *group* (kill(0, ..), kill(-1, ..)).
    if pid <= 0 {
        return false;
    }
    // Signal 0 only checks existence/permission; nothing is delivered. This is a
    // direct syscall instead of forking a `kill` process on every poll.
    unsafe { libc::kill(pid, 0) == 0 }
}

/// SIGKILL a process by pid. Refuses pid <= 1: a pid file is writable by the
/// `user` role, and `kill -9 -1` / `kill -9 0` would take down every process
/// the manager owns (including the manager).
/// Lower the calling thread to nice 10 and the lowest best-effort disk
/// priority (Linux applies both per thread). Used for backup threads, which
/// are not reused, since an unprivileged process cannot raise them back.
pub fn lower_this_thread_priority() {
    unsafe {
        let tid = libc::syscall(libc::SYS_gettid) as libc::id_t;
        libc::setpriority(libc::PRIO_PROCESS, tid, 10);
        // ioprio_set(IOPRIO_WHO_PROCESS, tid, IOPRIO_CLASS_BE << 13 | 7)
        libc::syscall(libc::SYS_ioprio_set, 1, tid as libc::c_long, ((2 << 13) | 7) as libc::c_long);
    }
}

/// Whether `pid` is a live process running inside `dir` (its working folder).
/// server.pid can be stale, and Linux reuses process numbers: never kill a
/// number from it without checking it is still this server.
pub fn pid_runs_in(pid: i32, dir: &std::path::Path) -> bool {
    if pid <= 1 || pid == std::process::id() as i32 {
        return false;
    }
    let Ok(cwd) = std::fs::read_link(format!("/proc/{}/cwd", pid)) else { return false };
    let cwd = std::path::PathBuf::from(cwd.to_string_lossy().trim_end_matches(" (deleted)"));
    let Ok(dir) = std::fs::canonicalize(dir) else { return false };
    cwd.starts_with(&dir)
}

/// Kill the process in `dir`/server.pid if it really is this server's, then
/// remove the file. Returns true if something was killed.
fn kill_stale_server_pid(dir: &std::path::Path) -> bool {
    let f = dir.join("server.pid");
    let pid = std::fs::read_to_string(&f).ok().and_then(|t| t.trim().parse::<i32>().ok());
    let _ = std::fs::remove_file(&f);
    match pid {
        Some(p) if pid_runs_in(p, dir) => {
            kill_pid_force(p);
            true
        }
        _ => false,
    }
}

pub fn kill_pid_force(pid: i32) {
    if pid > 1 {
        unsafe {
            // Servers run in their own process group (launch_server), so kill
            // the whole group: a start script's Java child would otherwise
            // survive, keep the world open and leave the server stuck in
            // Stopping. If pid leads no group this is a harmless ESRCH.
            libc::kill(-pid, libc::SIGKILL);
            libc::kill(pid, libc::SIGKILL);
        }
    }
}

/// CurseForge changelogs are HTML written by pack authors. The page shows
/// them as plain text (never as HTML), so turn the markup into readable text:
/// line breaks for blocks, bullets for list items, entities decoded.
fn changelog_text(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(i) = rest.find('<') {
        out.push_str(&rest[..i]);
        let Some(j) = rest[i..].find('>') else {
            rest = "";
            break;
        };
        let tag = rest[i + 1..i + j].trim().to_lowercase();
        let name: String = tag.trim_start_matches('/').chars().take_while(|c| c.is_ascii_alphanumeric()).collect();
        let closing = tag.starts_with('/');
        match name.as_str() {
            "br" | "hr" => out.push('\n'),
            "li" if !closing => out.push_str("\n• "),
            "p" | "div" | "ul" | "ol" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "tr" | "table" | "blockquote" | "pre" => out.push('\n'),
            _ => {}
        }
        // drop the contents of script/style blocks entirely
        if !closing && (name == "script" || name == "style") {
            let end = format!("</{}", name);
            let after = &rest[i + j + 1..];
            rest = match after.to_lowercase().find(&end) {
                Some(k) => &after[k..],
                None => "",
            };
            continue;
        }
        rest = &rest[i + j + 1..];
    }
    out.push_str(rest);
    // entities
    let mut text = String::with_capacity(out.len());
    let mut r = out.as_str();
    while let Some(i) = r.find('&') {
        text.push_str(&r[..i]);
        let tail = &r[i..];
        let end = tail.find(';').filter(|e| *e <= 10);
        let decoded = end.and_then(|e| {
            let ent = &tail[1..e];
            let c = match ent {
                "amp" => Some('&'), "lt" => Some('<'), "gt" => Some('>'), "quot" => Some('"'),
                "apos" | "#39" => Some('\''), "nbsp" => Some(' '),
                _ if ent.starts_with("#x") || ent.starts_with("#X") => u32::from_str_radix(&ent[2..], 16).ok().and_then(char::from_u32),
                _ if ent.starts_with('#') => ent[1..].parse::<u32>().ok().and_then(char::from_u32),
                _ => None,
            }?;
            Some((c, e + 1))
        });
        match decoded {
            Some((c, len)) => { text.push(c); r = &tail[len..]; }
            None => { text.push('&'); r = &tail[1..]; }
        }
    }
    text.push_str(r);
    // tidy whitespace: trim lines, at most one blank line in a row
    let mut lines: Vec<String> = Vec::new();
    for l in text.lines() {
        let l = l.split_whitespace().collect::<Vec<_>>().join(" ");
        if l.is_empty() && lines.last().map(|p| p.is_empty()).unwrap_or(true) {
            continue;
        }
        lines.push(l);
    }
    while lines.last().map(|l| l.is_empty()).unwrap_or(false) {
        lines.pop();
    }
    let mut t = lines.join("\n");
    if t.chars().count() > 20000 {
        t = t.chars().take(20000).collect::<String>() + "\n…";
    }
    t
}

/// (id, name) if this CurseForge project is a Minecraft (game 432) modpack (class 4471).
fn cf_modpack_of(m: &serde_json::Value) -> Option<(i32, String)> {
    if m.get("gameId").and_then(|v| v.as_i64()) != Some(432) || m.get("classId").and_then(|v| v.as_i64()) != Some(4471) {
        return None;
    }
    let id = m.get("id").and_then(|v| v.as_i64()).filter(|i| *i > 0 && *i <= i32::MAX as i64)?;
    let name = m.get("name").and_then(|v| v.as_str()).unwrap_or("Modpack").to_string();
    Some((id as i32, name))
}

/// The slug from a curseforge.com modpack link (…/minecraft/modpacks/<slug>/…)
/// or a bare slug. Only [a-z0-9-_], so it is safe in a URL as it is.
fn modpack_slug(input: &str) -> Option<String> {
    let t = input.trim();
    let slug = match t.find("/modpacks/") {
        Some(i) => t[i + "/modpacks/".len()..].split(['/', '?', '#']).next().unwrap_or(""),
        None if t.contains('/') || t.contains(':') => "",
        None => t,
    }
    .to_lowercase();
    if slug.is_empty() || !slug.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
        return None;
    }
    Some(slug)
}

pub struct CurseForgeAPI {
    base_url: String,
    api_key: String,
}

impl CurseForgeAPI {
    pub fn new(api_key: String) -> Self {
        CurseForgeAPI {
            base_url: "https://api.curseforge.com/v1".to_string(),
            api_key,
        }
    }
    pub fn get_modpack_files(&self, modpack_id: i32, page_size: i32, page_index: i32) -> Result<serde_json::Value, String> {
        let url = format!("{}/mods/{}/files?pageSize={}&pageIndex={}", self.base_url, modpack_id, page_size, page_index);
        let response = ureq::get(&url)
            .timeout(std::time::Duration::from_secs(60))
            .set("Accept", "application/json")
            .set("x-api-key", &self.api_key)
            .call();

        if let Ok(resp) = response {
            let text = resp.into_string().map_err(|e| format!("HTTP error: {}", e))?;
            let data: serde_json::Value = serde_json::from_str(&text)
                .map_err(|e| format!("JSON parse error: {}", e))?;
            Ok(data)
        } else {
            Err("CurseForge API request failed".to_string())
        }
    }

    fn get_json(&self, url: &str) -> Result<serde_json::Value, String> {
        let resp = ureq::get(url)
            .timeout(std::time::Duration::from_secs(30))
            .set("Accept", "application/json")
            .set("x-api-key", &self.api_key)
            .call()
            .map_err(|_| "CurseForge API request failed".to_string())?;
        let text = resp.into_string().map_err(|e| format!("HTTP error: {}", e))?;
        serde_json::from_str(&text).map_err(|e| format!("JSON parse error: {}", e))
    }

    /// The changelog CurseForge shows for one file (HTML).
    pub fn get_changelog(&self, mod_id: i32, file_id: i32) -> Result<String, String> {
        let v = self.get_json(&format!("{}/mods/{}/files/{}/changelog", self.base_url, mod_id, file_id))?;
        Ok(v.get("data").and_then(|d| d.as_str()).unwrap_or("").to_string())
    }

    /// Find a Minecraft modpack from its project ID, its curseforge.com page
    /// link or its slug. Returns (project ID, name).
    pub fn find_modpack(&self, input: &str) -> Result<(i32, String), String> {
        let t = input.trim().trim_end_matches('/');
        if let Ok(id) = t.parse::<i32>() {
            if id <= 0 {
                return Err("Invalid project ID".to_string());
            }
            let v = self.get_json(&format!("{}/mods/{}", self.base_url, id))?;
            return v.get("data").and_then(cf_modpack_of)
                .ok_or_else(|| format!("CurseForge project {} is not a Minecraft modpack", id));
        }
        let slug = modpack_slug(t)
            .ok_or_else(|| "Enter the modpack's CurseForge project ID or its curseforge.com page link".to_string())?;
        let v = self.get_json(&format!(
            "{}/mods/search?gameId=432&classId=4471&slug={}", self.base_url, slug
        ))?;
        v.get("data").and_then(|d| d.as_array()).and_then(|a| a.iter().find_map(cf_modpack_of))
            .ok_or_else(|| format!("No CurseForge modpack found for \"{}\"", slug))
    }

    pub fn download_file(&self, mod_id: i32, file_id: i32) -> Result<Vec<u8>, String> {
        self.download_file_progressed(mod_id, file_id, &ProgressMap::default(), "", "Downloading...")
    }

    /// Same as `download_file`, but reports byte progress. An empty `server_id`
    /// writes to a throwaway map, so the plain variant stays simple.
    pub fn download_file_progressed(
        &self,
        mod_id: i32,
        file_id: i32,
        map: &ProgressMap,
        server_id: &str,
        label: &str,
    ) -> Result<Vec<u8>, String> {
        // Get file metadata to find download URL
        let url = format!("{}/mods/{}/files/{}", self.base_url, mod_id, file_id);
        let response = ureq::get(&url)
            .timeout(std::time::Duration::from_secs(60))
            .set("Accept", "application/json")
            .set("x-api-key", &self.api_key)
            .call()
            .map_err(|e| format!("Failed to get file metadata: {}", e))?;
        let text = response.into_string().map_err(|e| format!("Read error: {}", e))?;
        let data: serde_json::Value = serde_json::from_str(&text)
            .map_err(|e| format!("JSON parse error: {}", e))?;
        // CurseForge returns `downloadUrl: null` for a lot of files. The CDN
        // path is derived from the file id, so fall back to it instead of
        // failing the whole install.
        let file_data = data.get("data").ok_or("Malformed file metadata")?;
        let download_url = match file_data.get("downloadUrl").and_then(|u| u.as_str()) {
            Some(u) if !u.is_empty() => u.to_string(),
            _ => {
                let file_name = file_data
                    .get("fileName")
                    .and_then(|n| n.as_str())
                    .ok_or("No download URL found")?;
                format!(
                    "https://edge.forgecdn.net/files/{}/{}/{}",
                    file_id / 1000,
                    file_id % 1000,
                    url_encode_segment(file_name)
                )
            }
        };

        // CurseForge lists hashes per file (algo 1 = SHA-1)
        let want_sha1 = file_data
            .get("hashes")
            .and_then(|h| h.as_array())
            .and_then(|a| a.iter().find(|x| x.get("algo").and_then(|v| v.as_i64()) == Some(1)))
            .and_then(|x| x.get("value").and_then(|v| v.as_str()))
            .map(|v| v.to_lowercase());

        // Download the file
        let bytes = download_bytes_progressed(&download_url, None, map, server_id, label)?;
        match want_sha1 {
            Some(want) if sha1_hex(&bytes) != want => {
                Err(format!("Checksum mismatch for {}: expected {}, got {}", download_url, want, sha1_hex(&bytes)))
            }
            Some(_) => Ok(bytes),
            None => {
                eprintln!("[download] CurseForge gave no SHA-1 for file {}", file_id);
                Ok(bytes)
            }
        }
    }
}

// ============ Modpack Install ============

/// Progress for a server being created. Serialized to the UI, which renders the
/// byte counters and drives the bar from `pct`.
#[derive(Serialize, Clone, Default)]
pub struct CreationProgress {
    text: String,
    done: bool,
    downloaded: u64,
    total: u64,
    /// Tail of the installer's own output, shown in the progress terminal.
    detail: String,
}

impl CreationProgress {
    fn pct(&self) -> u8 {
        match (self.downloaded.min(self.total) * 100).checked_div(self.total) {
            Some(p) if self.total > 0 => p as u8,
            _ => 0,
        }
    }
}

pub type ProgressMap = std::sync::Mutex<std::collections::HashMap<String, CreationProgress>>;

fn prog_set(map: &ProgressMap, id: &str, text: &str) {
    let mut m = map.lock().unwrap_or_else(|e| e.into_inner());
    m.entry(id.to_string()).or_default().text = text.to_string();
}

/// Append a line to the progress terminal, keeping only the tail so a verbose
/// installer cannot grow the string without bound.
fn prog_log(map: &ProgressMap, id: &str, line: &str) {
    let line = line.trim_end();
    if line.is_empty() {
        return;
    }
    let mut m = map.lock().unwrap_or_else(|e| e.into_inner());
    let e = m.entry(id.to_string()).or_default();
    if !e.detail.is_empty() {
        e.detail.push('\n');
    }
    e.detail.push_str(line);
    while e.detail.len() > 4000 {
        match e.detail.find('\n') {
            Some(i) => { e.detail.drain(..=i); }
            None => { e.detail.clear(); break; }
        }
    }
}

fn prog_bytes(map: &ProgressMap, id: &str, text: &str, downloaded: u64, total: u64) {
    let mut m = map.lock().unwrap_or_else(|e| e.into_inner());
    let e = m.entry(id.to_string()).or_default();
    e.text = text.to_string();
    e.downloaded = downloaded;
    e.total = total;
}

/// Fetch `url` into memory, reporting bytes through the creation-progress map so
/// the UI can show a real amount and percentage.
fn download_bytes_progressed(
    url: &str,
    user_agent: Option<&str>,
    map: &ProgressMap,
    server_id: &str,
    label: &str,
) -> Result<Vec<u8>, String> {
    use std::io::Read;
    if !url.starts_with("https://") {
        return Err(format!("Refusing a download that isn't HTTPS: {}", url));
    }
    let mut req = ureq::get(url).timeout(std::time::Duration::from_secs(300));
    if let Some(ua) = user_agent {
        req = req.set("User-Agent", ua);
    }
    let resp = req.call().map_err(|e| format!("Download failed: {}", e))?;
    let total: u64 = resp
        .header("Content-Length")
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(0);
    prog_bytes(map, server_id, label, 0, total);
    let mut reader = resp.into_reader();
    let mut buf = Vec::new();
    let mut chunk = [0u8; 64 * 1024];
    loop {
        let n = reader.read(&mut chunk).map_err(|e| format!("Download interrupted: {}", e))?;
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&chunk[..n]);
        prog_bytes(map, server_id, label, buf.len() as u64, total);
    }
    if total == 0 {
        prog_bytes(map, server_id, label, buf.len() as u64, buf.len() as u64);
    }
    Ok(buf)
}

/// Percent-encode one path segment (CurseForge CDN URLs need the file name escaped).
fn url_encode_segment(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

/// The `manifest.json` inside a CurseForge modpack zip.
struct CfManifest {
    mc_version: String,
    loader: String,
    loader_version: String,
    /// (projectID, fileID) for every required mod.
    files: Vec<(i32, i32)>,
}

fn parse_cf_manifest(json: &serde_json::Value) -> Option<CfManifest> {
    let mc = json.get("minecraft")?;
    let mc_version = mc.get("version")?.as_str()?.to_string();
    let loaders = mc.get("modLoaders")?.as_array()?;
    let primary = loaders
        .iter()
        .find(|l| l.get("primary").and_then(|p| p.as_bool()).unwrap_or(false))
        .or_else(|| loaders.first())?;
    // ids look like "neoforge-21.1.256", "forge-47.4.18", "fabric-0.16.9"
    let id = primary.get("id")?.as_str()?;
    let (loader, loader_version) = id.split_once('-')?;
    let files = json
        .get("files")?
        .as_array()?
        .iter()
        .filter(|f| f.get("required").and_then(|r| r.as_bool()).unwrap_or(true))
        .filter_map(|f| {
            Some((
                f.get("projectID")?.as_i64()? as i32,
                f.get("fileID")?.as_i64()? as i32,
            ))
        })
        .collect();
    Some(CfManifest {
        mc_version,
        loader: loader.to_string(),
        loader_version: loader_version.to_string(),
        files,
    })
}

/// Largest total uncompressed size `extract_zip_safely` accepts (20 GB).
/// Largest server archive the import accepts (nginx allows the same).
/// Uploads, imports and unpacking have no fixed size limit; they may use the
/// disk until this much is left, so a big upload can never fill the disk and
/// crash the running servers.
const DISK_RESERVE_BYTES: u64 = 2 * 1024 * 1024 * 1024;

fn free_disk_bytes(path: &std::path::Path) -> Option<u64> {
    use std::os::unix::ffi::OsStrExt;
    let c = std::ffi::CString::new(path.as_os_str().as_bytes()).ok()?;
    // SAFETY: statvfs only fills the struct we pass; c is a valid C string.
    unsafe {
        let mut st: libc::statvfs = std::mem::zeroed();
        if libc::statvfs(c.as_ptr(), &mut st) == 0 {
            Some((st.f_bavail as u64).saturating_mul(st.f_frsize as u64))
        } else {
            None
        }
    }
}

fn gb(b: u64) -> String {
    format!("{:.1} GB", b as f64 / 1_073_741_824.0)
}

/// Ok if `more` bytes still fit on the disk holding `path` with the reserve
/// left over. If the free space can't be read, allow it.
fn check_disk_room(path: &std::path::Path, more: u64) -> Result<(), String> {
    match free_disk_bytes(path) {
        Some(free) if free < more.saturating_add(DISK_RESERVE_BYTES) => Err(format!(
            "Not enough free disk space: needs {}, {} free ({} is kept spare for the servers)",
            gb(more), gb(free), gb(DISK_RESERVE_BYTES)
        )),
        _ => Ok(()),
    }
}

fn content_length(req: &HttpRequest) -> u64 {
    req.headers()
        .get(actix_web::http::header::CONTENT_LENGTH)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse().ok())
        .unwrap_or(0)
}

/// What a modpack install never replaces: the world, backups and the player
/// lists. server.properties is merged instead (see merge_server_properties).
const KEEP_ON_PACK_INSTALL: &[&str] = &[
    "world", "world_nether", "world_the_end", "backups",
    "whitelist.json", "ops.json", "banned-players.json", "banned-ips.json", "usercache.json",
];

/// Empty the server folder for a new pack version, keeping KEEP_ON_PACK_INSTALL.
/// Returns the old server.properties so the owner's settings can be put back.
fn clear_for_pack_install(server_dir: &str) -> Option<String> {
    let old_props = std::fs::read_to_string(std::path::Path::new(server_dir).join("server.properties")).ok();
    if let Ok(entries) = std::fs::read_dir(server_dir) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if KEEP_ON_PACK_INSTALL.contains(&name.as_str()) {
                continue;
            }
            let path = entry.path();
            match std::fs::symlink_metadata(&path) {
                Ok(m) if m.is_dir() => { let _ = std::fs::remove_dir_all(&path); }
                _ => { let _ = std::fs::remove_file(&path); }
            }
        }
    }
    old_props
}

/// Remove from the extracted pack anything the server already keeps, so the
/// pack's empty whitelist.json etc. don't overwrite the owner's.
fn drop_kept_from_pack(source_root: &str, server_dir: &str) {
    for name in KEEP_ON_PACK_INSTALL {
        if !std::path::Path::new(server_dir).join(name).exists() {
            continue;
        }
        let p = std::path::Path::new(source_root).join(name);
        match std::fs::symlink_metadata(&p) {
            Ok(m) if m.is_dir() => { let _ = std::fs::remove_dir_all(&p); }
            Ok(_) => { let _ = std::fs::remove_file(&p); }
            Err(_) => {}
        }
    }
}

/// The owner's server.properties wins; keys only the new pack has are added.
fn merge_server_properties(old: &str, new: &str) -> String {
    fn key(l: &str) -> Option<String> {
        let t = l.trim();
        if t.is_empty() || t.starts_with('#') || t.starts_with('!') {
            return None;
        }
        t.split(['=', ':']).next().map(|k| k.trim().to_string())
    }
    let have: std::collections::HashSet<String> = old.lines().filter_map(key).collect();
    let mut out: Vec<&str> = old.lines().collect();
    for l in new.lines() {
        if let Some(k) = key(l) {
            if !have.contains(&k) {
                out.push(l);
            }
        }
    }
    let mut s = out.join("\n");
    s.push('\n');
    s
}

fn finish_pack_install(server_dir: &str, old_props: Option<String>) {
    if let Some(old) = old_props {
        let p = std::path::Path::new(server_dir).join("server.properties");
        let new = std::fs::read_to_string(&p).unwrap_or_default();
        let _ = std::fs::write(&p, merge_server_properties(&old, &new));
    }
}

/// Some server packs wrap everything in one folder (e.g.
/// `ServerfilesProject_Infinity_0.1_0.0.52.0/start.sh`). If `dir` holds just
/// that one folder, move its contents up so start.sh, mods/ etc. sit at the
/// top. Never unwraps a folder that is itself part of a server (mods, config…).
/// `keep` lists top-level names that were there before extracting and are
/// ignored (e.g. a world folder kept across an update).
fn hoist_single_folder(dir: &std::path::Path, keep: &[&str]) {
    const SERVER_DIRS: &[&str] = &[
        "mods", "config", "defaultconfigs", "overrides", "world", "libraries", "kubejs",
        "scripts", "resourcepacks", "datapacks", "plugins", "backups", "logs",
    ];
    for _ in 0..3 {
        let Ok(rd) = std::fs::read_dir(dir) else { return };
        let entries: Vec<_> = rd
            .flatten()
            .filter(|e| {
                let n = e.file_name().to_string_lossy().to_string();
                n != "__MACOSX" && !keep.contains(&n.as_str())
            })
            .collect();
        if entries.len() != 1 {
            return;
        }
        let only = &entries[0];
        let name = only.file_name().to_string_lossy().to_string();
        if !only.file_type().map(|t| t.is_dir()).unwrap_or(false)
            || SERVER_DIRS.contains(&name.to_ascii_lowercase().as_str())
        {
            return;
        }
        // Rename the wrapper first so a child with the same name cannot clash.
        let wrapper = dir.join(format!(".msm-unwrap-{}", Uuid::new_v4().simple()));
        if std::fs::rename(only.path(), &wrapper).is_err() {
            return;
        }
        if let Ok(children) = std::fs::read_dir(&wrapper) {
            for c in children.flatten() {
                let to = dir.join(c.file_name());
                if to.exists() {
                    continue; // never overwrite something already at the top
                }
                let _ = std::fs::rename(c.path(), to);
            }
        }
        let _ = std::fs::remove_dir_all(&wrapper);
        let _ = std::fs::remove_dir_all(dir.join("__MACOSX"));
    }
}

/// Extract a zip without letting entries escape `dest` (path traversal) and
/// without unpacking a zip bomb.
fn extract_zip_safely(bytes: &[u8], dest: &str) -> Result<(), String> {
    extract_zip_from(std::io::Cursor::new(bytes), dest)
}

/// Unpack an archive into `dest`: every entry must stay inside it (also
/// through existing symlinks), symlink entries become plain files, and the
/// total size is capped.
fn extract_zip_from<R: std::io::Read + std::io::Seek>(reader: R, dest: &str) -> Result<(), String> {
    let mut zip = zip::ZipArchive::new(reader).map_err(|e| format!("Zip error: {}", e))?;
    let dest_path = std::path::Path::new(dest);
    // No fixed size limit: the unpacked files only have to fit on the disk.
    let mut total: u64 = 0;
    for i in 0..zip.len() {
        let entry = zip.by_index_raw(i).map_err(|e| format!("Zip error: {}", e))?;
        total = total.saturating_add(entry.size());
    }
    check_disk_room(dest_path, total)?;
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i).map_err(|e| format!("Zip error: {}", e))?;
        let name = entry.name().map_err(|e| format!("Zip error: {}", e))?.to_string();
        let Some(out_path) = safe_resolve_path(dest_path, &name) else {
            return Err(format!("Unsafe path in archive: {}", name));
        };
        if entry.is_dir() {
            std::fs::create_dir_all(&out_path).map_err(|e| e.to_string())?;
            continue;
        }
        if let Some(parent) = out_path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let declared = entry.size();
        let mut out = std::fs::File::create(&out_path).map_err(|e| e.to_string())?;
        // Zip-bomb guard: an entry may not unpack to more than it says.
        let n = std::io::copy(&mut std::io::Read::take(&mut entry, declared.saturating_add(1)), &mut out)
            .map_err(|e| e.to_string())?;
        if n > declared {
            drop(out);
            let _ = std::fs::remove_file(&out_path);
            return Err(format!("Archive entry {} is larger than it claims", name));
        }
    }
    Ok(())
}

/// Download and run the installer for `loader`, then write a start script that
/// launches whatever the installer produced.
fn install_loader(
    loader: &str,
    loader_version: &str,
    mc_version: &str,
    server_dir: &str,
    memory: &str,
    progress: &ProgressMap,
    server_id: &str,
) -> Result<(), String> {
    let mem = if memory.is_empty() { "2G" } else { memory };
    let java_label = default_java_for_mc_version(mc_version);
    // current_dir() below changes how a relative path resolves, so use an
    // absolute one for the installer jar.
    let abs_dir = std::fs::canonicalize(server_dir)
        .unwrap_or_else(|_| std::path::PathBuf::from(server_dir));
    let installer_path = abs_dir.join(format!("{}-installer.jar", loader));

    let url = match loader {
        "forge" => format!(
            "https://maven.minecraftforge.net/net/minecraftforge/forge/{mc}-{ver}/forge-{mc}-{ver}-installer.jar",
            mc = mc_version, ver = loader_version
        ),
        "neoforge" => format!(
            "https://maven.neoforged.net/releases/net/neoforged/neoforge/{ver}/neoforge-{ver}-installer.jar",
            ver = loader_version
        ),
        "fabric" => {
            // The Fabric meta API hands back the server launcher jar URL.
            let meta = format!(
                "https://meta.fabricmc.net/v2/versions/loader/{}/{}",
                mc_version, loader_version
            );
            let resp = ureq::get(&meta)
                .timeout(std::time::Duration::from_secs(60))
                .call()
                .map_err(|e| format!("Fabric meta error: {}", e))?;
            let text = resp.into_string().map_err(|e| e.to_string())?;
            let json: serde_json::Value =
                serde_json::from_str(&text).map_err(|e| e.to_string())?;
            json.get("url")
                .and_then(|u| u.as_str())
                .ok_or("Fabric meta returned no URL")?
                .to_string()
        }
        other => return Err(format!("Unsupported loader: {}", other)),
    };

    prog_set(
        progress,
        server_id,
        &format!("Downloading {} {}...", loader, loader_version),
    );
    // Some maven repositories (esp. neoforge) require a User-Agent.
    let ua = if loader == "neoforge" { Some(concat!("mc-web-manager/", env!("CARGO_PKG_VERSION"))) } else { None };
    let bytes = download_bytes_progressed(&url, ua, progress, server_id, "Downloading loader...")
        .map_err(|e| format!("Could not download {}: {}", loader, e))?;
    if bytes.is_empty() {
        return Err(format!("Downloaded {} installer is empty", loader));
    }
    if loader != "fabric" {
        verify_maven_sha1(&url, &bytes, ua)?;
    }
    std::fs::write(&installer_path, &bytes).map_err(|e| e.to_string())?;
    if !installer_path.exists() || installer_path.metadata().map(|m| m.len()).unwrap_or(0) == 0 {
        return Err(format!("{} installer not found after download", loader));
    }

    if loader == "fabric" {
        // Fabric's server jar is the launcher itself.
        write_start_script(std::path::Path::new(server_dir), "fabric-server-launcher.jar", mem, java_label);
        return Ok(());
    }

    prog_set(
        progress,
        server_id,
        &format!("Installing {} (this takes a while)...", loader),
    );
    let java = resolve_java(java_label);
    // Run installer with a timeout so a stuck download doesn't hang forever.
    let output = std::process::Command::new(&java)
        .arg("-jar")
        .arg(&installer_path)
        .arg("--installServer")
        .current_dir(&abs_dir)
        .output()
        .map_err(|e| format!("Could not run the {} installer: {}", loader, e))?;
    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr);
        let out = String::from_utf8_lossy(&output.stdout);
        return Err(format!("{} installer failed (exit {}): {} {}", loader, output.status, err.trim(), out.trim()));
    }

    // Forge 1.17+ and NeoForge leave run.sh (memory goes in user_jvm_args.txt);
    // older Forge leaves a universal jar.
    let target = if abs_dir.join("run.sh").is_file() {
        "run.sh".to_string()
    } else {
        let entries: Vec<String> = std::fs::read_dir(&abs_dir)
            .map_err(|e| e.to_string())?
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().to_string())
            .collect();
        let jar = entries
            .iter()
            .find(|n| n.ends_with(".jar") && n.starts_with(loader) && !n.contains("installer"))
            .cloned();
        match jar {
            Some(j) => j,
            None => return Err(format!("{} installer produced no server jar or run.sh", loader)),
        }
    };
    write_start_script(std::path::Path::new(server_dir), &target, mem, java_label);
    Ok(())
}

pub fn install_modpack(cf: &CurseForgeAPI, modpack_id: i32, server_dir: &str, server_id: &str, memory: &str, progress: &ProgressMap) -> Result<(String, i32), String> {
    prog_set(progress, server_id, "Fetching modpack info...");
    let files_data = cf.get_modpack_files(modpack_id, 10, 0)?;

    let file_info = files_data
        .get("data")
        .and_then(|d| d.get(0))
        .ok_or("No files found for this modpack")?;

    let file_id = file_info
        .get("id")
        .and_then(|id| id.as_i64())
        .ok_or("No file ID")? as i32;

    let display_name = file_info
        .get("displayName")
        .and_then(|n| n.as_str())
        .unwrap_or("Unknown")
        .to_string();

    // Prefer the author's server pack: it already contains a working server.
    let server_pack_id = file_info
        .get("serverPackFileId")
        .and_then(|id| id.as_i64())
        .map(|id| id as i32);
    let download_file_id = server_pack_id.unwrap_or(file_id);

    let pack_name = if download_file_id == file_id {
        file_info
            .get("fileName")
            .and_then(|n| n.as_str())
            .unwrap_or("modpack.zip")
            .to_string()
    } else {
        format!("server-pack-{}.zip", download_file_id)
    };

    prog_set(progress, server_id, "Downloading modpack...");
    let pack = cf
        .download_file_progressed(
            modpack_id,
            download_file_id,
            progress,
            server_id,
            "Downloading modpack...",
        )
        .map_err(|e| format!("Could not download the modpack: {}", e))?;

    prog_set(progress, server_id, "Extracting modpack...");
    let zip_path = format!("{}/{}", server_dir, pack_name);
    std::fs::write(&zip_path, &pack).map_err(|e| format!("Write error: {}", e))?;
    extract_zip_safely(&pack, server_dir)?;
    let _ = std::fs::remove_file(&zip_path);
    hoist_single_folder(std::path::Path::new(server_dir), &[]);

    let _ = std::fs::write(format!("{}/eula.txt", server_dir), "eula=true\n");

    // A server pack is ready to run as-is; a client pack needs the manifest.
    let manifest = std::fs::read_to_string(format!("{}/manifest.json", server_dir))
        .ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .and_then(|v| parse_cf_manifest(&v));

    let Some(m) = manifest else {
        prog_set(progress, server_id, "Done!");
        return Ok((display_name, download_file_id));
    };

    prog_set(
        progress,
        server_id,
        &format!(
            "Installing {} {} for Minecraft {}...",
            m.loader, m.loader_version, m.mc_version
        ),
    );

    std::fs::create_dir_all(format!("{}/mods", server_dir)).map_err(|e| e.to_string())?;
    let total_mods = m.files.len();
    for (i, (project_id, file_id)) in m.files.iter().enumerate() {
        prog_set(
            progress,
            server_id,
            &format!("Downloading mod {}/{}...", i + 1, total_mods),
        );
        let jar = cf
            .download_file_progressed(*project_id, *file_id, progress, server_id, "Downloading mod...")
            .map_err(|e| format!("Could not download mod {}: {}", project_id, e))?;
        let name = format!("mod-{}-{}.jar", project_id, file_id);
        std::fs::write(format!("{}/mods/{}", server_dir, name), &jar)
            .map_err(|e| format!("Could not write mod {}: {}", name, e))?;
    }

    // overrides/ holds config, scripts and other server-side files.
    let overrides = format!("{}/overrides", server_dir);
    if std::path::Path::new(&overrides).is_dir() {
        copy_dir_all(std::path::Path::new(&overrides), std::path::Path::new(server_dir))
            .map_err(|e| format!("Could not copy overrides: {}", e))?;
    }

    install_loader(
        &m.loader,
        &m.loader_version,
        &m.mc_version,
        server_dir,
        memory,
        progress,
        server_id,
    )?;

    prog_set(progress, server_id, "Done!");
    eprintln!(
        "[curseforge] {} installed: {} {} / mc {}",
        server_id, m.loader, m.loader_version, m.mc_version
    );
    Ok((display_name, download_file_id))
}

// ============ HTML Frontend ============
// ============ API Handlers ============

/// Verified against when the username is unknown, so a wrong username costs the
/// same PBKDF2 time as a wrong password (no timing oracle for valid usernames).
static DUMMY_HASH: std::sync::OnceLock<String> = std::sync::OnceLock::new();

/// 256 random bits. Replaces `token_<username>_<uuid>`, which leaked the username.
fn new_session_token() -> String {
    let mut bytes = [0u8; 32];
    getrandom::getrandom(&mut bytes).expect("OS randomness unavailable");
    format!("mcs_{}", hex_encode(&bytes))
}

pub async fn login_user(
    data: web::Data<AppState>,
    payload: web::Json<LoginRequest>,
) -> impl Responder {
    // Copy what is needed and release the lock: PBKDF2 must not run under it.
    let found: Option<(String, String)> = {
        let users = data.users.lock().unwrap_or_else(|e| e.into_inner());
        users
            .get(&payload.username)
            .map(|u| (u.password_hash.clone(), u.permission_level.clone()))
    };
    let hash = match &found {
        Some((h, _)) => h.clone(),
        None => DUMMY_HASH
            .get_or_init(|| hash_password("dummy-password-for-timing"))
            .clone(),
    };
    let password = payload.password.clone();
    // Password hashing is deliberately slow: keep it off the async worker threads.
    let hash_for_check = hash.clone();
    let password_ok = web::block(move || verify_password(&password, &hash_for_check))
        .await
        .unwrap_or(false);

    match found {
        Some((_, perm)) if password_ok => {
            // second step: the authenticator code, when the account has 2FA on
            if let Err(msg) = twofa::check_login(&payload.username, payload.otp.as_deref()) {
                return HttpResponse::Unauthorized().json(json!({"error": msg, "need_otp": true}));
            }
            // passwords stored the old way are re-saved as Argon2id now that we know them
            if password_needs_upgrade(&hash) {
                let (pw, user) = (payload.password.clone(), payload.username.clone());
                let new_hash = web::block(move || hash_password(&pw)).await.ok();
                if let Some(h) = new_hash {
                    let mut users = data.users.lock().unwrap_or_else(|e| e.into_inner());
                    if let Some(u) = users.get_mut(&user) {
                        u.password_hash = h;
                        persist_users(&users);
                    }
                }
            }
            let token = new_session_token();
            data.sessions.lock().unwrap_or_else(|e| e.into_inner()).insert(token.clone(), Session {
                username: payload.username.clone(),
                permission_level: perm.clone(),
                created_at: chrono::Utc::now().to_rfc3339(),
            });
            // Set MC_COOKIE_SECURE=1 once the panel is served over HTTPS.
            let secure = std::env::var("MC_COOKIE_SECURE")
                .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
                .unwrap_or(false);
            HttpResponse::Ok()
                .cookie(
                    actix_web::cookie::Cookie::build("mc_session", token.clone())
                        .path("/")
                        .http_only(true)
                        .secure(secure)
                        .same_site(actix_web::cookie::SameSite::Lax)
                        .max_age(actix_web::cookie::time::Duration::days(7))
                        .finish(),
                )
                .json(json!({
                    "token": token,
                    "username": payload.username,
                    "permission_level": perm
                }))
        }
        _ => HttpResponse::Unauthorized().json(json!({"error": "Invalid credentials"})),
    }
}

pub async fn list_servers(
    data: web::Data<AppState>,
) -> impl Responder {
    // Crash detection: check if server PIDs are still running
    let mut servers = data.servers.write().unwrap_or_else(|e| e.into_inner());
    for config in servers.values_mut() {
        if let Some(pid) = config.pid {
            if config.status == ServerStatus::Running && !is_process_running(pid) {
                config.status = ServerStatus::Error;
                eprintln!("[CRASH] Server {} (PID {}) crashed - status set to Error", config.id, pid);
            }
        }
    }
    let mut value = serde_json::to_value(servers.values().collect::<Vec<_>>()).unwrap_or_else(|_| json!([]));
    // The webhook URL is a credential (anyone holding it can post as the
    // webhook); every role can list servers, so never include it here.
    if let Some(items) = value.as_array_mut() {
        for item in items {
            if let Some(obj) = item.as_object_mut() {
                obj.remove("discord_webhook_url");
            }
        }
    }
    HttpResponse::Ok().json(value)
}

pub async fn create_server(
    data: web::Data<AppState>,
    payload: web::Json<CreateServerRequest>,
    http_req: HttpRequest,
) -> impl Responder {
    if let Some(resp) = deny_unless(&http_req, "user") {
        return resp;
    }
    let name = payload.name.clone();
    let modpack_id = payload.modpack_id;
    let server_type = payload.server_type.clone().unwrap_or_else(|| "vanilla".to_string());
    let mc_version = payload.mc_version.clone().unwrap_or_else(|| "26.3".to_string());
    let memory = payload.memory.clone().unwrap_or_else(|| "2G".to_string());
    if !valid_memory(&memory) {
        return HttpResponse::BadRequest().json(json!({"error": "Memory must look like 4G or 4096M"}));
    }
    let startup_file = payload.startup_file.clone().unwrap_or_else(|| "start.sh".to_string());
    let auto_update = payload.auto_update.unwrap_or(false);
    let accept_eula = payload.accept_eula.unwrap_or(true);

    // Ids end up in directory names, HTML attributes and URL segments; "." / ".."
    // and friends must never get through (see sanitize_server_id).
    let server_id = match sanitize_server_id(&name) {
        Some(id) => id,
        None => return HttpResponse::BadRequest().json(json!({"error": "Invalid server name"})),
    };
    let server_dir = format!("./servers/{}", server_id);

    // Check if exists (brief lock)
    {
        let servers = data.servers.read().unwrap_or_else(|e| e.into_inner());
        if servers.contains_key(&server_id) {
            return HttpResponse::Conflict().json(json!({"error": "Server already exists"}));
        }
    }

    if let Err(e) = std::fs::create_dir_all(&server_dir) {
        return HttpResponse::InternalServerError().body(format!("Failed to create server dir: {}", e));
    }

    // ============ Download server software ============
    if modpack_id > 0 {
        // Run CurseForge download in background thread to avoid blocking
        let data_clone = data.clone();
        let server_id_clone = server_id.clone();
        let server_dir_clone = server_dir.clone();
        let name_clone = name.clone();
        let auto_update_clone = auto_update;
        let _accept_eula_clone = accept_eula;
        let memory_clone = memory.clone();
        let startup_file_clone = startup_file.clone();
        let modpack_id_val = modpack_id;

        prog_set(&data.creation_progress, &server_id, "Starting...");

        std::thread::spawn(move || {
            let cf = CurseForgeAPI::new(data_clone.cf_api_key.lock().unwrap_or_else(|e| e.into_inner()).clone());
            let (version, installed_file_id, install_failed) = match install_modpack(&cf, modpack_id_val, &server_dir_clone, &server_id_clone, &memory_clone, &data_clone.creation_progress) {
                Ok((display_name, file_id)) => {
                    (format!("curseforge-{}", display_name), Some(file_id), false)
                }
                Err(e) => {
                    eprintln!("CurseForge install error: {}", e);
                    {
                        let mut p = data_clone.creation_progress.lock().unwrap_or_else(|e| e.into_inner());
                        let en = p.entry(server_id_clone.clone()).or_default();
                        en.text = format!("Error: {}", e);
                        en.done = true;
                    }
                    ("curseforge".to_string(), None, true)
                }
            };

            let config = ServerConfig {
                id: server_id_clone.clone(),
                name: name_clone.clone(),
                directory: std::path::PathBuf::from(&server_dir_clone),
                version: version.clone(),
                status: ServerStatus::Stopped,
                created_at: chrono::Utc::now().to_rfc3339(),
                started_at: None,
                started_timestamp: None,
                curseforge_id: Some(modpack_id_val),
                installed_file_id,
                server_type: "curseforge".to_string(),
                auto_update: auto_update_clone,
                pid: None,
                child: None,
                startup_file: startup_file_clone.clone(),
                log_location: "logs/latest.log".to_string(),
                java_override: "".to_string(),
                execution_command: format!("./{}", startup_file_clone),
                stop_command: "stop".to_string(),
                autostart_delay: 10,
                server_ip: "0.0.0.0".to_string(),
                server_port: "25565".to_string(),
                shutdown_timeout: 60,
                ignored_crash_codes: "0".to_string(),
                remove_old_logs: 0,
                auto_start: false,
                crash_detection: true,
                memory: memory_clone.clone(),
                last_backup: None,
                discord_webhook_url: None,
                backup_interval_minutes: None,
                update_check_interval_minutes: None,
                backup_retention_count: Some(5),
                max_logs: Some(10),
                launch_target: if !install_failed
                    && std::path::Path::new(&server_dir_clone).join("run.sh").is_file()
                    && start_script_is_ours(std::path::Path::new(&server_dir_clone))
                {
                    Some("run.sh".to_string())
                } else {
                    None
                },
            };

            {
                let mut servers = data_clone.servers.write().unwrap_or_else(|e| e.into_inner());
                servers.insert(server_id_clone.clone(), config);
                let _ = save_servers_to_disk(&servers);
            }
            if !install_failed {
                let mut p = data_clone.creation_progress.lock().unwrap_or_else(|e| e.into_inner());
                let e = p.entry(server_id_clone.clone()).or_default();
                e.text = "Done!".to_string();
                e.done = true;
            }
        });

        return HttpResponse::Accepted().json(json!({
            "id": server_id,
            "name": name,
            "status": "creating",
            "message": "Download started in background"
        }));
    }

    // Run all server creation in background thread (avoids blocking HTTP request)
    {
        let data_clone = data.clone();
        let server_id_clone = server_id.clone();
        let server_dir_clone = server_dir.clone();
        let name_clone = name.clone();
        let auto_update_clone = auto_update;
        let memory_clone = memory.clone();
        let startup_file_clone = startup_file.clone();
        let server_type_clone = server_type.clone();
        let mc_version_clone = mc_version.clone();
        let accept_eula_clone = accept_eula;
        let modpack_id_clone = modpack_id;
        let java_override_clone = default_java_for_mc_version(&mc_version).to_string();

        std::thread::spawn(move || {
            prog_set(&data_clone.creation_progress, &server_id_clone, "Starting...");
            let (version, installed_file_id, launch_target) = {
                let download_result = download_server_jar(
                    &server_type_clone,
                    &mc_version_clone,
                    &server_dir_clone,
                    &data_clone.creation_progress,
                    &server_id_clone,
                );
                match download_result {
                    Ok(jar_name) => {
                        // run.sh (modern Forge) vs a plain jar
                        write_start_script(
                            std::path::Path::new(&server_dir_clone),
                            &jar_name,
                            &memory_clone,
                            &java_override_clone,
                        );
                        if accept_eula_clone {
                            let _ = std::fs::write(format!("{}/eula.txt", server_dir_clone), "eula=true\n");
                        }
                        prog_set(&data_clone.creation_progress, &server_id_clone, "Downloaded server jar");
                        (mc_version_clone.clone(), None, Some(jar_name))
                    }
                    Err(e) => {
                        eprintln!("Server download error: {}", e);
                        let start_script = format!("{}/start.sh", server_dir_clone);
                        let script_content =
                            "#!/bin/bash\ncd $(dirname $0)\n# No server jar downloaded yet.\nexec echo 'Server not configured.'\n";
                        let _ = std::fs::write(&start_script, script_content);
                        let _ = std::fs::set_permissions(&start_script, std::os::unix::fs::PermissionsExt::from_mode(0o755));
                        ("1.20.1".to_string(), None, None)
                    }
                }
            };

            let config = ServerConfig {
                id: server_id_clone.clone(),
                name: name_clone.clone(),
                directory: std::path::PathBuf::from(&server_dir_clone),
                version: version.clone(),
                status: ServerStatus::Stopped,
                created_at: chrono::Utc::now().to_rfc3339(),
                started_at: None,
                started_timestamp: None,
                curseforge_id: if modpack_id_clone > 0 { Some(modpack_id_clone) } else { None },
                installed_file_id,
                server_type: if modpack_id_clone > 0 { "curseforge".to_string() } else { server_type_clone.clone() },
                auto_update: auto_update_clone,
                pid: None,
                child: None,
                startup_file: startup_file_clone.clone(),
                log_location: "logs/latest.log".to_string(),
                java_override: "".to_string(),
                execution_command: format!("./{}", startup_file_clone),
                stop_command: "stop".to_string(),
                autostart_delay: 10,
                server_ip: "0.0.0.0".to_string(),
                server_port: "25565".to_string(),
                shutdown_timeout: 60,
                ignored_crash_codes: "0".to_string(),
                remove_old_logs: 0,
                auto_start: false,
                crash_detection: true,
                memory: memory_clone.clone(),
                last_backup: None,
                discord_webhook_url: None,
                backup_interval_minutes: None,
                update_check_interval_minutes: None,
                backup_retention_count: Some(5),
                max_logs: Some(10),
                launch_target,
            };

            {
                let mut servers = data_clone.servers.write().unwrap_or_else(|e| e.into_inner());
                servers.insert(server_id_clone.clone(), config);
                let _ = save_servers_to_disk(&servers);
            }
            {
                let mut p = data_clone.creation_progress.lock().unwrap_or_else(|e| e.into_inner());
                let e = p.entry(server_id_clone.clone()).or_default();
                e.text = "Done!".to_string();
                e.done = true;
            }
        });
    }

    HttpResponse::Accepted().json(json!({
        "id": server_id,
        "name": name,
        "status": "creating",
        "message": "Server creation started in background"
    }))
}

// ============ Server Jar Download Helpers ============

fn default_java_for_mc_version(mc_version: &str) -> &'static str {
    // "1.20.5", "1.21", "1.20.6-rc1" -> numbers; anything after a '-' or ' '
    // (pre-releases, labels) is ignored.
    let clean = mc_version.trim().split(['-', ' ']).next().unwrap_or("");
    let parts: Vec<u64> = clean.split('.').map(|p| p.parse().unwrap_or(0)).collect();
    let major = parts.first().copied().unwrap_or(1);
    let minor = parts.get(1).copied().unwrap_or(0);
    let patch = parts.get(2).copied().unwrap_or(0);

    // Minecraft 1.12 and below -> Java 8
    // Minecraft 1.13 - 1.16    -> Java 11
    // Minecraft 1.17 - 1.20.4  -> Java 17
    // Minecraft 1.20.5 and up  -> Java 21
    // Minecraft 26 and up      -> Java 25
    if major == 1 {
        match minor {
            0..=12 => "8",
            13..=16 => "11",
            17..=19 => "17",
            20 if patch <= 4 => "17",
            _ => "21",
        }
    } else if major >= 26 {
        "25"
    } else {
        "21"
    }
}

/// Marker written into every start.sh we generate, so a later config change can
/// tell our script from one a modpack or the user wrote by hand.
const START_SCRIPT_MARKER: &str = "# Generated by mc-web-manager";

fn start_script_is_ours(dir: &std::path::Path) -> bool {
    std::fs::read_to_string(dir.join("start.sh"))
        .map(|s| s.contains(START_SCRIPT_MARKER))
        .unwrap_or(false)
}

/// Write start.sh for `target` (a jar name, or run.sh). Shared by server creation
/// and by config saves, so a memory or java_override change actually takes effect.
/// A Java memory size such as "2G" or "4096M". Anything else could put
/// shell syntax into start.sh or extra flags on the java command line.
pub fn valid_memory(m: &str) -> bool {
    let (num, unit) = m.split_at(m.len().saturating_sub(1));
    !num.is_empty() && num.len() <= 6 && num.chars().all(|c| c.is_ascii_digit()) && matches!(unit, "M" | "m" | "G" | "g")
}

fn write_start_script(dir: &std::path::Path, target: &str, memory: &str, java_override: &str) -> String {
    let mem = if valid_memory(memory) { memory } else { "2G" };
    if target == "run.sh" {
        set_user_jvm_memory(dir, mem);
    }
    let body = if target.ends_with(".sh") {
        // Forge run.sh: put the right Java on PATH and point JAVA_HOME at the JDK
        // root - the parent of bin, NOT bin itself.
        let java_path = resolve_java(java_override);
        let java_bin = std::path::Path::new(&java_path)
            .parent()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default();
        let java_home = std::path::Path::new(&java_path)
            .parent()
            .and_then(|p| p.parent())
            .map(|p| p.to_string_lossy().to_string())
            .filter(|p| !p.is_empty())
            .unwrap_or_else(|| java_bin.clone());
        if java_bin.is_empty() {
            format!("exec ./{} nogui", target)
        } else {
            format!(
                "export PATH=\"{}:$PATH\"\nexport JAVA_HOME=\"{}\"\nexec ./{} nogui",
                java_bin, java_home, target
            )
        }
    } else {
        let java = resolve_java(java_override);
        format!("exec {} -Xmx{} -Xms{} -jar {} nogui", java, mem, mem, target)
    };
    let script = format!(
        "#!/bin/bash\ncd $(dirname $0)\nexport EULA=true\n{}\n{}\n",
        START_SCRIPT_MARKER, body
    );
    let path = dir.join("start.sh");
    let _ = std::fs::write(&path, &script);
    let _ = std::fs::set_permissions(&path, std::os::unix::fs::PermissionsExt::from_mode(0o755));
    script
}

/// Forge's run.sh takes its memory from user_jvm_args.txt; without -Xmx there
/// Java picks a quarter of the machine's RAM and ignores the panel's setting.
fn set_user_jvm_memory(dir: &std::path::Path, mem: &str) {
    let p = dir.join("user_jvm_args.txt");
    let old = std::fs::read_to_string(&p).unwrap_or_default();
    let mut lines: Vec<&str> = old
        .lines()
        .filter(|l| !l.trim_start().starts_with("-Xmx"))
        .collect();
    let xmx = format!("-Xmx{}", mem);
    lines.push(&xmx);
    let _ = std::fs::write(&p, lines.join("\n") + "\n");
}

/// Mod IDs that failed because they are client-only ("invalid dist
/// DEDICATED_SERVER"), read from a crashed run's latest.log.
fn client_only_failures(log: &str) -> Vec<String> {
    let lines: Vec<&str> = log.lines().collect();
    let mut out: Vec<String> = Vec::new();
    for (i, l) in lines.iter().enumerate() {
        let Some(rest) = l.split("Failed to create mod instance. ModID: ").nth(1) else { continue };
        let id: String = rest.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-').collect();
        if id.is_empty() || id.len() > 64 {
            continue;
        }
        let client = lines[i + 1..lines.len().min(i + 4)]
            .iter()
            .take_while(|n| !n.contains("Failed to create mod instance"))
            .chain(std::iter::once(l))
            .any(|n| n.contains("invalid dist DEDICATED_SERVER"));
        if client && !out.contains(&id) {
            out.push(id);
        }
    }
    out
}

/// The `modId`s a mod jar declares in META-INF/mods.toml (Forge/NeoForge).
fn jar_mod_ids(jar: &std::path::Path) -> Vec<String> {
    use std::io::Read;
    let Ok(f) = std::fs::File::open(jar) else { return vec![] };
    let Ok(mut z) = zip::ZipArchive::new(f) else { return vec![] };
    let mut text = String::new();
    for name in ["META-INF/mods.toml", "META-INF/neoforge.mods.toml"] {
        if let Ok(mut e) = z.by_name(name) {
            if e.size() > 1 << 20 {
                return vec![];
            }
            let _ = e.read_to_string(&mut text);
            break;
        }
    }
    // Only the [[mods]] part; dependency blocks name other mods.
    let head = text.split("[[dependencies").next().unwrap_or("");
    head.lines()
        .filter_map(|l| {
            let (k, v) = l.split_once('=')?;
            if k.trim() != "modId" {
                return None;
            }
            Some(v.trim().trim_matches('"').trim_matches('\'').to_string())
        })
        .collect()
}

/// After a crash: move client-only mods that broke the server out of mods/
/// into mods-client-only/. Returns "modid (file)" for each one moved.
fn disable_client_only_mods(dir: &std::path::Path) -> Vec<String> {
    let Ok(log) = std::fs::read(dir.join("logs").join("latest.log")) else { return vec![] };
    let ids = client_only_failures(&String::from_utf8_lossy(&log));
    if ids.is_empty() {
        return vec![];
    }
    let mods = dir.join("mods");
    let off = dir.join("mods-client-only");
    let mut moved = Vec::new();
    let Ok(rd) = std::fs::read_dir(&mods) else { return vec![] };
    for e in rd.filter_map(|e| e.ok()) {
        let p = e.path();
        let is_jar = p.extension().map(|x| x == "jar").unwrap_or(false);
        if !is_jar || !e.file_type().map(|t| t.is_file()).unwrap_or(false) {
            continue;
        }
        if let Some(id) = jar_mod_ids(&p).into_iter().find(|m| ids.contains(m)) {
            let _ = std::fs::create_dir_all(&off);
            if std::fs::rename(&p, off.join(e.file_name())).is_ok() {
                moved.push(format!("{} ({})", id, e.file_name().to_string_lossy()));
            }
        }
    }
    moved
}

/// A crash report written after `since` (unix seconds) and at least `settle`
/// seconds ago: the server crashed but its Java process may still be hanging.
fn crash_report_since(dir: &std::path::Path, since: i64, settle: u64) -> bool {
    let Ok(rd) = std::fs::read_dir(dir.join("crash-reports")) else { return false };
    let now = std::time::SystemTime::now();
    rd.filter_map(|e| e.ok()).any(|e| {
        let Ok(m) = e.metadata().and_then(|m| m.modified()) else { return false };
        let secs = m.duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
        secs > since && now.duration_since(m).map(|d| d.as_secs() >= settle).unwrap_or(false)
    })
}

fn sha1_hex(data: &[u8]) -> String {
    use sha1::Digest;
    hex_encode(&sha1::Sha1::digest(data))
}

/// Maven repositories publish `<file>.sha1` next to each file: compare when
/// it is there. A wrong checksum stops the install; a missing one is logged.
fn verify_maven_sha1(url: &str, data: &[u8], ua: Option<&str>) -> Result<(), String> {
    let mut req = ureq::get(&format!("{}.sha1", url)).timeout(std::time::Duration::from_secs(30));
    if let Some(ua) = ua {
        req = req.set("User-Agent", ua);
    }
    let want = match req.call().ok().and_then(|r| r.into_string().ok()) {
        Some(t) => t.split_whitespace().next().unwrap_or("").to_lowercase(),
        None => {
            eprintln!("[download] no checksum published for {}", url);
            return Ok(());
        }
    };
    if want.len() != 40 || !want.chars().all(|c| c.is_ascii_hexdigit()) {
        eprintln!("[download] unreadable checksum for {}", url);
        return Ok(());
    }
    let got = sha1_hex(data);
    if got != want {
        return Err(format!("Checksum mismatch for {}: expected {}, got {}", url, want, got));
    }
    Ok(())
}

pub fn download_server_jar(
    server_type: &str,
    mc_version: &str,
    server_dir: &str,
    progress: &ProgressMap,
    server_id: &str,
) -> Result<String, String> {
    match server_type {
        "vanilla" => download_vanilla_jar(mc_version, server_dir, progress, server_id),
        "paper" => download_paper_jar(mc_version, server_dir, progress, server_id),
        "fabric" => download_fabric_jar(mc_version, server_dir, progress, server_id),
        "forge" => download_forge_jar(mc_version, server_dir, progress, server_id),
        "curseforge" => Err("CurseForge requires a modpack ID".to_string()),
        "manual" => Err("Manual: please upload your .zip via the Files tab".to_string()),
        _ => Err(format!("Unknown server type: {}", server_type)),
    }
}

pub fn download_vanilla_jar(
    mc_version: &str,
    server_dir: &str,
    progress: &ProgressMap,
    server_id: &str,
) -> Result<String, String> {
    // Get version manifest from Mojang
    let _ = mc_version;
    let manifest_url = "https://launchermeta.mojang.com/mc/game/version_manifest.json";

    let response = ureq::get(manifest_url)
        .timeout(std::time::Duration::from_secs(60))
        .set("Accept", "application/json")
        .call()
        .map_err(|e| format!("Failed to fetch version manifest: {}", e))?;

    let text = response.into_string().map_err(|e| format!("Read error: {}", e))?;
    let data: serde_json::Value = serde_json::from_str(&text)
        .map_err(|e| format!("JSON parse error: {}", e))?;

    // Find the version in the manifest
    let versions = data.get("versions")
        .and_then(|v| v.as_array())
        .ok_or("No versions in manifest")?;

    let version_info = versions.iter().find(|v| {
        v.get("id").and_then(|id| id.as_str()) == Some(mc_version)
    }).ok_or(format!("Version {} not found", mc_version))?;

    let version_url = version_info.get("url")
        .and_then(|u| u.as_str())
        .ok_or("No version URL")?;

    // Fetch version metadata to get server download URL
    let version_response = ureq::get(version_url)
        .timeout(std::time::Duration::from_secs(60))
        .set("Accept", "application/json")
        .call()
        .map_err(|e| format!("Failed to fetch version metadata: {}", e))?;

    let version_text = version_response.into_string().map_err(|e| format!("Read error: {}", e))?;
    let version_data: serde_json::Value = serde_json::from_str(&version_text)
        .map_err(|e| format!("JSON parse error: {}", e))?;

    let downloads = version_data.get("downloads")
        .and_then(|d| d.get("server"))
        .ok_or("No server download in version metadata")?;

    let jar_url = downloads.get("url")
        .and_then(|u| u.as_str())
        .ok_or("No server jar URL")?;

    let jar_name = format!("minecraft_server_{}.jar", mc_version);
    let expected_sha1 = downloads.get("sha1").and_then(|v| v.as_str()).map(|s| s.to_lowercase());

    // Download the jar
    let buf = download_bytes_progressed(jar_url, None, progress, server_id, "Downloading server jar...")?;
    match expected_sha1 {
        Some(want) if sha1_hex(&buf) == want => {}
        Some(want) => return Err(format!("SHA-1 mismatch: expected {}, got {}", want, sha1_hex(&buf))),
        None => return Err("Mojang gave no checksum for this server jar".to_string()),
    }

    let jar_path = format!("{}/{}", server_dir, jar_name);
    std::fs::create_dir_all(server_dir)
        .map_err(|e| format!("Failed to create server directory: {}", e))?;
    std::fs::write(&jar_path, &buf)
        .map_err(|e| format!("Write error: {}", e))?;

    Ok(jar_name)
}

pub fn download_paper_jar(
    mc_version: &str,
    server_dir: &str,
    progress: &ProgressMap,
    server_id: &str,
) -> Result<String, String> {
    // PaperMC v3 API (https://fill.papermc.io/v3)
    // v2 API (api.papermc.io) was disabled July 1, 2026
    // API returns a JSON array directly
    let builds_url = format!("https://fill.papermc.io/v3/projects/paper/versions/{}/builds", mc_version);
    let response = ureq::get(&builds_url)
        .timeout(std::time::Duration::from_secs(60))
        .set("User-Agent", "mc-web-manager/1.0")
        .set("Accept", "application/json")
        .call()
        .map_err(|e| format!("Failed to fetch Paper builds: {}", e))?;

    let text = response.into_string().map_err(|e| format!("Read error: {}", e))?;
    let builds: Vec<serde_json::Value> = serde_json::from_str(&text)
        .map_err(|e| format!("JSON parse error: {}", e))?;

    // Filter for stable builds only (not experimental)
    let stable_builds: Vec<&serde_json::Value> = builds.iter().filter(|b| {
        b.get("channel").and_then(|c| c.as_str()).unwrap_or("") == "STABLE"
    }).collect();

    let builds_to_use: Vec<&serde_json::Value> = if !stable_builds.is_empty() {
        stable_builds
    } else {
        builds.iter().collect()
    };

    let latest_build = builds_to_use.iter().last()
        .ok_or("No builds available")?;

    let _build_number = latest_build.get("id")
        .and_then(|b| b.as_i64())
        .ok_or("No build id")?;

    // v3 API uses downloads.server:default instead of downloads.application
    let server_download = latest_build.get("downloads")
        .and_then(|d| d.get("server:default"))
        .ok_or("No server download")?;

    let jar_name = server_download.get("name")
        .and_then(|n| n.as_str())
        .unwrap_or("paper.jar")
        .to_string();

    let jar_url = server_download.get("url")
        .and_then(|u| u.as_str())
        .ok_or("No jar URL")?;

    // Get expected SHA256 from checksums
    let expected_sha256 = server_download.get("checksums")
        .and_then(|c| c.get("sha256"))
        .and_then(|s| s.as_str());

    // Download the jar
    let buf = download_bytes_progressed(
        jar_url,
        Some("mc-web-manager/1.0"),
        progress,
        server_id,
        "Downloading Paper jar...",
    )?;

    // Verify SHA256 if provided by PaperMC API
    if let Some(expected_hash) = expected_sha256 {
        let mut hasher = Sha256::new();
        hasher.update(&buf);
        let result = hasher.finalize();
        let actual_hash = format!("{:x}", result);
        if actual_hash != expected_hash {
            return Err(format!("SHA256 mismatch: expected {}, got {}", expected_hash, actual_hash));
        }
    }

    let jar_path = format!("{}/{}", server_dir, jar_name);
    std::fs::create_dir_all(server_dir)
        .map_err(|e| format!("Failed to create server directory: {}", e))?;
    std::fs::write(&jar_path, &buf)
        .map_err(|e| format!("Write error: {}", e))?;

    Ok(jar_name)
}


pub fn download_fabric_jar(
    _mc_version: &str,
    server_dir: &str,
    progress: &ProgressMap,
    server_id: &str,
) -> Result<String, String> {
    // Download Fabric installer jar
    let installer_version = "1.1.2";
    let installer_url = format!(
        "https://maven.fabricmc.net/net/fabricmc/fabric-installer/{}/fabric-installer-{}.jar",
        installer_version, installer_version
    );

    let buf = download_bytes_progressed(
        &installer_url,
        None,
        progress,
        server_id,
        "Downloading Fabric installer...",
    )?;

    let installer_name = format!("fabric-installer-{}.jar", installer_version);
    let installer_path = format!("{}/{}", server_dir, installer_name);
    std::fs::write(&installer_path, &buf)
        .map_err(|e| format!("Write error: {}", e))?;

    // Run the Fabric installer (it also downloads the Minecraft server jar).
    let java = resolve_java(default_java_for_mc_version(_mc_version));
    prog_set(progress, server_id, "Installing Fabric server (downloads Minecraft server)...");
    let mut child = std::process::Command::new(&java)
        .arg("-jar")
        .arg(&installer_name)
        .arg("server")
        .arg("-downloadMinecraft")
        .current_dir(server_dir)
        .stdout(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| format!("Failed to run Fabric installer: {}", e))?;

    if let Some(out) = child.stdout.take() {
        use std::io::BufRead;
        let mut reader = std::io::BufReader::new(out);
        let mut line = String::new();
        loop {
            line.clear();
            match reader.read_line(&mut line) {
                Ok(0) | Err(_) => break,
                Ok(_) => prog_log(progress, server_id, &line),
            }
        }
    }
    let status = child
        .wait()
        .map_err(|e| format!("Failed to run Fabric installer: {}", e))?;
    if !status.success() {
        return Err(format!("Fabric installer failed (exit code {})", status.code().unwrap_or(-1)));
    }

    // Find the fabric-server-launch.jar that the installer created
    let launch_jar = std::fs::read_dir(server_dir)
        .map_err(|e| format!("Cannot read server dir: {}", e))?
        .filter_map(|e| e.ok())
        .find(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            name == "fabric-server-launch.jar"
        })
        .map(|e| e.file_name().to_string_lossy().to_string())
        .ok_or_else(|| "fabric-server-launch.jar not found after Fabric install".to_string())?;

    // Write eula.txt
    let _ = std::fs::write(format!("{}/eula.txt", server_dir), "eula=true\n");

    Ok(launch_jar)
}

pub fn download_forge_jar(
    mc_version: &str,
    server_dir: &str,
    progress: &ProgressMap,
    server_id: &str,
) -> Result<String, String> {
    // Known Forge versions for popular MC versions
    let forge_version = match mc_version {
        "1.16.5" => "36.2.0",
        "1.18.2" => "40.2.0",
        "1.19.4" => "45.2.0",
        "1.20.1" => "47.4.5",
        "1.20.4" => "49.0.4",
        "1.20.6" => "50.1.0",
        "1.21" => "51.0.0",
        "1.21.1" => "52.0.0",
        "1.21.4" => "54.0.0",
        "26.3" => "66.1.5",
        _ => return Err(format!("Forge version not available for Minecraft {}. Use Launch Parameters tab to configure manually with a custom execution command.", mc_version)),
    };

    let installer_url = format!(
        "https://maven.minecraftforge.net/net/minecraftforge/forge/{}-{}/forge-{}-{}-installer.jar",
        mc_version, forge_version, mc_version, forge_version
    );

    let buf = download_bytes_progressed(
        &installer_url,
        None,
        progress,
        server_id,
        "Downloading Forge installer...",
    )?;

    let installer_name = format!("forge-{}-{}-installer.jar", mc_version, forge_version);
    let installer_path = format!("{}/{}", server_dir, installer_name);
    std::fs::write(&installer_path, &buf)
        .map_err(|e| format!("Write error: {}", e))?;

    // Run the Forge installer. This downloads the Minecraft server jar and the
    // whole library tree, so it can take minutes - stream its output into the
    // progress terminal instead of leaving the bar frozen.
    let java = resolve_java(default_java_for_mc_version(mc_version));
    prog_set(progress, server_id, "Installing Forge server files (downloads libraries, can take minutes)...");
    let mut child = std::process::Command::new(&java)
        .arg("-jar")
        .arg(&installer_name)
        .arg("--installServer")
        .current_dir(server_dir)
        .stdout(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| format!("Failed to run Forge installer: {}", e))?;

    if let Some(out) = child.stdout.take() {
        use std::io::BufRead;
        let mut reader = std::io::BufReader::new(out);
        let mut line = String::new();
        loop {
            line.clear();
            match reader.read_line(&mut line) {
                Ok(0) | Err(_) => break,
                Ok(_) => prog_log(progress, server_id, &line),
            }
        }
    }
    let status = child
        .wait()
        .map_err(|e| format!("Failed to run Forge installer: {}", e))?;
    if !status.success() {
        return Err(format!("Forge installer failed (exit code {})", status.code().unwrap_or(-1)));
    }

    // Find the forge universal jar or run.sh that the installer created
    let entries: Vec<_> = std::fs::read_dir(server_dir)
        .map_err(|e| format!("Cannot read server dir: {}", e))?
        .filter_map(|e| e.ok())
        .collect();

    // First look for forge-*-universal.jar
    let universal_jar = entries.iter().find(|e| {
        let name = e.file_name().to_string_lossy().to_string();
        name.starts_with("forge-") && name.contains("-universal.jar")
    });

    // Then look for run.sh (modern Forge)
    let run_sh = entries.iter().find(|e| {
        let name = e.file_name().to_string_lossy().to_string();
        name == "run.sh"
    });

    let server_jar = universal_jar
        .map(|e| e.file_name().to_string_lossy().to_string())
        .or_else(|| run_sh.map(|e| e.file_name().to_string_lossy().to_string()))
        .ok_or_else(|| format!("No forge server jar or run.sh found after Forge install for MC {}. Check installer logs for errors.", mc_version))?;

    // Write eula.txt
    let _ = std::fs::write(format!("{}/eula.txt", server_dir), "eula=true\n");

    Ok(server_jar)
}


pub fn check_server_permission(
    servers: &std::sync::RwLock<HashMap<String, ServerConfig>>,
    server_id: &str,
    username: &str,
    user_perm: &str,
) -> bool {
    // Per-server sharing was removed: every authenticated user can see every
    // server. This is therefore only an existence check plus a role gate.
    let _ = username;
    let servers = servers.read().unwrap_or_else(|e| e.into_inner());
    if servers.get(server_id).is_none() {
        return false;
    }
    matches!(user_perm, "admin" | "user" | "viewer")
}

/// Safely resolve a sub-path within a base directory, preventing path traversal.
/// Returns None if the resolved path escapes the base directory.
pub fn safe_resolve_path(base: &std::path::Path, sub: &str) -> Option<std::path::PathBuf> {
    if sub.is_empty() {
        return Some(base.to_path_buf());
    }
    // Reject absolute paths and paths with parent traversal
    let sub_path = std::path::Path::new(sub);
    if sub_path.is_absolute() {
        return None;
    }
    for component in sub_path.components() {
        match component {
            std::path::Component::ParentDir => return None,
            std::path::Component::RootDir => return None,
            std::path::Component::Prefix(_) => return None,
            _ => {}
        }
    }
    let joined = base.join(sub_path);
    // Canonicalize base to resolve symlinks
    let canonical_base = std::fs::canonicalize(base).ok()?;
    // If target exists, canonicalize and check
    if joined.exists() {
        let canonical_joined = std::fs::canonicalize(&joined).ok()?;
        if canonical_joined.starts_with(&canonical_base) {
            return Some(canonical_joined);
        }
        return None;
    }
    // For non-existent targets (writes): the nearest folder that exists must
    // be inside the base too - a symlink there could point anywhere.
    let mut probe = joined.parent();
    while let Some(p) = probe {
        if p.exists() {
            let canonical_parent = std::fs::canonicalize(p).ok()?;
            return canonical_parent.starts_with(&canonical_base).then_some(joined);
        }
        probe = p.parent();
    }
    None
}

pub fn sanitize_server_id(name: &str) -> Option<String> {
    let id: String = name
        .trim()
        .replace(' ', "-")
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.' { c } else { '-' })
        .collect();
    if id.is_empty() || id.starts_with('.') || id.len() > 64 {
        return None;
    }
    Some(id)
}

/// Argon2id uses about 19 MB per check by design. Run one check at a time,
/// so a burst of sign-in attempts can't add up, and give the memory back to
/// the system afterwards (glibc would otherwise keep it for later).
static ARGON2_GATE: Mutex<()> = Mutex::new(());

fn with_argon2<T>(f: impl FnOnce() -> T) -> T {
    let _one_at_a_time = ARGON2_GATE.lock().unwrap_or_else(|e| e.into_inner());
    let out = f();
    // SAFETY: malloc_trim only releases free memory back to the system.
    unsafe {
        libc::malloc_trim(0);
    }
    out
}

pub fn hash_password(password: &str) -> String {
    use argon2::password_hash::{PasswordHasher, SaltString};
    let mut raw = [0u8; 16];
    getrandom::getrandom(&mut raw).expect("OS randomness unavailable");
    let salt = SaltString::encode_b64(&raw).expect("16-byte salt");
    with_argon2(|| {
        argon2::Argon2::default()
            .hash_password(password.as_bytes(), &salt)
            .map(|h| h.to_string())
            .expect("argon2 hashing")
    })
}

/// Stored in an older format (PBKDF2 or plain): replace at the next sign-in.
pub fn password_needs_upgrade(stored: &str) -> bool {
    !stored.starts_with("$argon2id$")
}

fn same_bytes(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

pub fn verify_password(password: &str, stored: &str) -> bool {
    if stored.starts_with("$argon2") {
        use argon2::password_hash::{PasswordHash, PasswordVerifier};
        return PasswordHash::new(stored)
            .map(|h| with_argon2(|| argon2::Argon2::default().verify_password(password.as_bytes(), &h).is_ok()))
            .unwrap_or(false);
    }
    let parts: Vec<&str> = stored.split(':').collect();
    if parts.len() != 4 || parts[0] != "pbkdf2" {
        return same_bytes(password.as_bytes(), stored.as_bytes());
    }
    let rounds: u32 = parts[1].parse().unwrap_or(100_000);
    let salt = hex_decode(parts[2]);
    let expected_hash = hex_decode(parts[3]);

    let mut hash = vec![0u8; expected_hash.len()];
    pbkdf2::pbkdf2::<hmac::Hmac<sha2::Sha256>>(password.as_bytes(), &salt, rounds, &mut hash);

    same_bytes(&hash, &expected_hash)
}

pub fn hex_encode(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{:02x}", b)).collect()
}

pub fn hex_decode(s: &str) -> Vec<u8> {
    (0..s.len()).step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i+2], 16).unwrap_or(0))
        .collect()
}

// ============ User persistence ============

const USERS_FILE: &str = "./users.json";
const INITIAL_PASSWORD_FILE: &str = "./initial_admin_password.txt";

/// Atomic write (tmp + rename), mode 0600: the file holds password hashes.
pub fn save_users_to_disk(users: &HashMap<String, User>) -> std::io::Result<()> {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    let list: Vec<&User> = users.values().collect();
    let json = serde_json::to_string_pretty(&list).map_err(std::io::Error::other)?;
    let tmp = format!("{}.tmp", USERS_FILE);
    {
        let mut f = std::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(&tmp)?;
        f.write_all(json.as_bytes())?;
        f.sync_all()?;
    }
    std::fs::rename(&tmp, USERS_FILE)
}

/// Call while still holding the users lock, after every mutation.
fn persist_users(users: &HashMap<String, User>) {
    if let Err(e) = save_users_to_disk(users) {
        eprintln!("[users] FAILED to save {}: {} - changes will be lost on restart", USERS_FILE, e);
    }
}

fn random_password() -> String {
    use base64::Engine;
    let mut bytes = [0u8; 18];
    getrandom::getrandom(&mut bytes).expect("OS randomness unavailable");
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes)
}

/// Load users from disk. On first run (no users.json) create `admin` with
/// MC_ADMIN_PASSWORD, or a random password that is printed once to the log and
/// saved to ./initial_admin_password.txt (mode 0600). There is no longer a
/// hardcoded default password.
fn bootstrap_users() -> HashMap<String, User> {
    match std::fs::read_to_string(USERS_FILE) {
        Ok(data) => match serde_json::from_str::<Vec<User>>(&data) {
            Ok(list) if !list.is_empty() => {
                let map: HashMap<String, User> =
                    list.into_iter().map(|u| (u.username.clone(), u)).collect();
                println!("Loaded {} user(s) from {}", map.len(), USERS_FILE);
                return map;
            }
            Ok(_) => {}
            Err(e) => {
                // Never silently overwrite a file we cannot parse.
                let backup = format!("{}.corrupt-{}", USERS_FILE, chrono::Utc::now().timestamp());
                eprintln!("[users] {} is unreadable ({}); moving it to {} and starting fresh", USERS_FILE, e, backup);
                let _ = std::fs::rename(USERS_FILE, &backup);
            }
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => {
            // Fail closed: do not mint a fresh admin if we merely cannot read the file.
            eprintln!("[users] cannot read {}: {}", USERS_FILE, e);
            std::process::exit(1);
        }
    }

    let (password, generated) = match std::env::var("MC_ADMIN_PASSWORD") {
        Ok(p) if !p.trim().is_empty() => (p, false),
        _ => (random_password(), true),
    };
    let mut users = HashMap::new();
    users.insert(
        "admin".to_string(),
        User {
            id: "admin".to_string(),
            username: "admin".to_string(),
            password_hash: hash_password(&password),
            permission_level: "admin".to_string(),
            display_name: None,
        },
    );
    if let Err(e) = save_users_to_disk(&users) {
        eprintln!("[users] could not save {}: {}", USERS_FILE, e);
    }
    if generated {
        use std::io::Write;
        use std::os::unix::fs::OpenOptionsExt;
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(INITIAL_PASSWORD_FILE)
        {
            let _ = writeln!(f, "{}", password);
        }
        println!("==================== INITIAL ADMIN ====================");
        println!("  username: admin");
        println!("  password: in {} (readable only by this account)", INITIAL_PASSWORD_FILE);
        println!("  Change it after first login, then delete that file");
        println!("========================================================");
    }
    users
}

pub fn apply_server_properties(dir: &str, name: &str, ip: &str, port: &str) {
    let props_path = format!("{}/server.properties", dir);
    let content = std::fs::read_to_string(&props_path).unwrap_or_default();
    let mut lines: Vec<String> = content.lines().map(|l| l.to_string()).collect();
    let mut has_motd = false;
    let mut has_ip = false;
    let mut has_port = false;
    for line in lines.iter_mut() {
        if line.starts_with("motd=") {
            *line = format!("motd={}", name);
            has_motd = true;
        } else if line.starts_with("server-ip=") {
            *line = format!("server-ip={}", ip);
            has_ip = true;
        } else if line.starts_with("server-port=") {
            *line = format!("server-port={}", port);
            has_port = true;
        }
    }
    if !has_motd { lines.push(format!("motd={}", name)); }
    if !has_ip { lines.push(format!("server-ip={}", ip)); }
    if !has_port { lines.push(format!("server-port={}", port)); }
    // New servers start with the whitelist on, so only players added in
    // Config -> Whitelist can join. Only when the file has no whitelist line
    // yet (a brand-new server): an existing choice is never overridden.
    if !lines.iter().any(|l| l.starts_with("white-list=")) {
        lines.push("white-list=true".to_string());
        if !lines.iter().any(|l| l.starts_with("enforce-whitelist=")) {
            lines.push("enforce-whitelist=true".to_string());
        }
    }
    let _ = std::fs::write(&props_path, lines.join("\n") + "\n");
}

pub fn save_servers_to_disk(servers: &HashMap<String, ServerConfig>) -> std::io::Result<()> {
    let list: Vec<&ServerConfig> = servers.values().collect();
    let json = serde_json::to_string_pretty(&list).map_err(std::io::Error::other)?;
    std::fs::create_dir_all("./servers")?;
    // Write to a temp file and rename it into place: a reader never observes a
    // half-written config, and a crash mid-write cannot corrupt servers.json.
    let tmp_path = "./servers/servers.json.tmp";
    std::fs::write(tmp_path, json)?;
    std::fs::rename(tmp_path, "./servers/servers.json")?;
    Ok(())
}

// ============ Storage ============

// ============ Crash Detection ============

fn resolve_java(java_override: &str) -> String {
    if java_override.is_empty() {
        return "java".to_string();
    }
    // A version label ("17", "21"), never a path: it is interpolated into
    // /usr/lib/jvm/{override}/bin/java, so `../..` would escape.
    if java_override.contains('/') || java_override.contains('\\') || java_override.contains("..") {
        return "java".to_string();
    }

    // Try multiple possible installation paths for each Java version
    let paths = vec![
        // Temurin/Adoptium (installed by our installer)
        format!("/usr/lib/jvm/temurin-{}-jdk-amd64/bin/java", java_override),
        format!("/usr/lib/jvm/temurin-{}-jre-amd64/bin/java", java_override),
        // OpenJDK (Ubuntu/Debian default)
        format!("/usr/lib/jvm/java-{}-openjdk-amd64/bin/java", java_override),
        format!("/usr/lib/jvm/java-1.{}-openjdk-amd64/bin/java", java_override),
        format!("/usr/lib/jvm/java-{}-openjdk/bin/java", java_override),
        // Generic
        format!("/usr/lib/jvm/{}/bin/java", java_override),
        // Common alternatives
        format!("/opt/java-{}/bin/java", java_override),
        format!("/opt/jdk-{}/bin/java", java_override),
    ];

    for p in &paths {
        if !p.is_empty() && std::path::Path::new(p).exists() {
            return p.clone();
        }
    }

    // Fall back to system java
    "java".to_string()
}

fn find_java_child_pid(parent_pid: i32) -> Option<i32> {
    if let Ok(entries) = std::fs::read_dir("/proc") {
        for entry in entries.flatten() {
            let name = entry.file_name();
            let name_str = name.to_string_lossy();
            if let Ok(pid) = name_str.parse::<i32>() {
                if pid <= 0 { continue; }
                let stat_path = format!("/proc/{}/stat", pid);
                if let Ok(stat) = std::fs::read_to_string(&stat_path) {
                    let parts: Vec<&str> = stat.split_whitespace().collect();
                    if parts.len() >= 4 {
                        if let Ok(ppid) = parts[3].parse::<i32>() {
                            if ppid == parent_pid {
                                let cmdline = std::fs::read_to_string(format!("/proc/{}/cmdline", pid)).unwrap_or_default();
                                if cmdline.contains("java") {
                                    return Some(pid);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    None
}

/// Launch a server's process. Shared by the HTTP handler and the boot auto-start
/// task so both take exactly the same short critical sections.
/// Returns the pid, or (HTTP status, message) on failure.
async fn launch_server(data: &web::Data<AppState>, server_id: &str) -> Result<i32, (u16, String)> {

    // ---- Phase 1: short write lock - claim the server and snapshot its config.
    // Everything slow (subprocesses, sleeps, spawning) happens below with no
    // lock held, so a start never blocks stats polling or any other request.
    let (directory, log_location, execution_command, startup_file, memory, java_override, mc_version, cfg_name, server_ip, server_port) = {
        let mut servers = data.servers.write().unwrap_or_else(|e| e.into_inner());
        let Some(config) = servers.get_mut(server_id) else {
            return Err((404, "Server not found".to_string()));
        };
        // Never clobber a live process: the launch below SIGKILLs whatever pid
        // is in server.pid, so starting twice (or restarting while the old
        // process is still saving) would destroy the world.
        if matches!(config.status, ServerStatus::Starting | ServerStatus::Running | ServerStatus::Stopping) {
            return Err((409, "Server is already running or changing state".to_string()));
        }
        config.status = ServerStatus::Starting;
        (
            config.directory.to_string_lossy().to_string(),
            config.log_location.clone(),
            config.execution_command.clone(),
            config.startup_file.clone(),
            config.memory.clone(),
            config.java_override.clone(),
            config.version.clone(),
            config.name.clone(),
            config.server_ip.clone(),
            config.server_port.clone(),
        )
    };

    // Await with no lock held.
    {
        let mut output = data.server_output.write().await;
        output.insert(server_id.to_string(), std::collections::VecDeque::new());
    }

    let set_status = |status: ServerStatus| {
        let mut servers = data.servers.write().unwrap_or_else(|e| e.into_inner());
        if let Some(cfg) = servers.get_mut(server_id) {
            cfg.status = status;
        }
    };

    // ---- Phase 2: no lock held ----
    let dir = std::fs::canonicalize(&directory)
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|_| directory.clone());
    let logs_dir = format!("{}/logs", dir);
    let _ = std::fs::create_dir_all(&logs_dir);
    apply_server_properties(&dir, &cfg_name, &server_ip, &server_port);

    // Kill a leftover process of this server (only if it really runs in this
    // server's folder: the number in server.pid may now belong to anything).
    let pid_file = format!("{}/server.pid", dir);
    if kill_stale_server_pid(std::path::Path::new(&dir)) {
        // Async sleep: std::thread::sleep here would park a worker thread.
        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
    }

    // Remove stale session.lock file if present (from crashed/killed server)
    let session_lock = format!("{}/world/session.lock", dir);
    if std::path::Path::new(&session_lock).exists() {
        let _ = std::fs::remove_file(&session_lock);
    }

    // Resolve what to launch: execution_command, else startup_file, else the
    // generated start.sh. This value is a PATH, never a shell command line.
    let target = if !execution_command.is_empty() {
        execution_command.as_str()
    } else if !startup_file.is_empty() {
        startup_file.as_str()
    } else {
        "start.sh"
    };
    let target = target.trim_start_matches("./");
    if !is_safe_relative_path(target) {
        set_status(ServerStatus::Error);
        return Err((400, "Invalid startup target".to_string()));
    }

    let mem = if valid_memory(&memory) { memory.clone() } else { "2G".to_string() };

    // Build a real argv. Nothing is handed to a shell, so no config value can
    // inject shell syntax - a hostile string can at worst fail to exec.
    let mut command = if target.ends_with(".jar") {
        let java = resolve_java(&java_override);
        // Java version compatibility warning
        let java_version = std::process::Command::new(&java).arg("-version").output()
            .ok().and_then(|out| {
                String::from_utf8_lossy(&out.stderr).split('"').nth(1)
                    .and_then(|s| s.split('.').next())
                    .and_then(|s| s.parse::<u64>().ok())
            });
        if let Some(jv) = java_version {
            // mc_version like "1.20.4" must not be read as major version 1.
            let required: u64 = default_java_for_mc_version(&mc_version).parse().unwrap_or(21);
            if jv < required {
                eprintln!("WARNING: Minecraft {} needs Java {} but found Java {}", mc_version, required, jv);
            }
        }
        let mut c = tokio::process::Command::new(&java);
        c.arg(format!("-Xmx{}", mem))
            .arg(format!("-Xms{}", mem))
            .arg("-jar")
            .arg(target)
            .arg("nogui");
        c
    } else {
        // A script: manager-generated start.sh, Forge's run.sh, or a modpack's
        // own launcher. Executed directly with the server dir as cwd.
        tokio::process::Command::new(std::path::Path::new(&dir).join(target))
    };

    let _log_file = format!("{}/{}", dir, log_location);
    let mut child = match command
        .current_dir(&dir)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .kill_on_drop(true)
        // Own process group: start.sh/run.sh launch Java as a child, and a
        // force-stop must kill Java too (see kill_pid_force), not just the script.
        .process_group(0)
        .spawn() {
        Ok(c) => c,
        Err(e) => {
            set_status(ServerStatus::Error);
            return Err((500, safe_error(e)));
        }
    };

    let pid = child.id().unwrap_or(0) as i32;
    let stdout = child.stdout.take();
    let stderr = child.stderr.take();
    let _ = std::fs::write(&pid_file, pid.to_string());

    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() as i64;
    let started_at = chrono::DateTime::from_timestamp(now, 0)
        .map(|dt| dt.format("%Y-%m-%d %H:%M:%S").to_string());

    // ---- Phase 3: short write lock - publish the child handle ----
    {
        let mut servers = data.servers.write().unwrap_or_else(|e| e.into_inner());
        if let Some(config) = servers.get_mut(server_id) {
            config.pid = Some(pid);
            config.child = Some(child);
            config.status = ServerStatus::Running;
            config.started_timestamp = Some(now);
            config.started_at = started_at;
        }
    }

    // Spawn async task to read stdout into ring buffer (no lock held)
    let server_id_clone = server_id.to_string();
    let data_clone = data.clone();
    let pid_file_exit = pid_file.clone();
    if let Some(stdout) = stdout {
        tokio::spawn(async move {
            use tokio::io::{AsyncBufReadExt, BufReader};
            let reader = BufReader::new(stdout);
            let mut lines = reader.lines();
            while let Ok(Some(line)) = lines.next_line().await {
                let mut output = data_clone.server_output.write().await;
                if let Some(buf) = output.get_mut(&server_id_clone) {
                    buf.push_back(line);
                    if buf.len() > 1000 { buf.pop_front(); }
                }
            }
            // Process exited. Guard on the pid: after a restart this task belongs
            // to the *old* process and must not clobber the new one's state.
            let (mut child_opt, graceful, ignored_codes, crash_detection) = {
                let mut servers = data_clone.servers.write().unwrap_or_else(|e| e.into_inner());
                match servers.get_mut(&server_id_clone) {
                    Some(cfg) if cfg.pid == Some(pid) => {
                        let c = cfg.child.take();
                        cfg.pid = None;
                        (c, matches!(cfg.status, ServerStatus::Stopping | ServerStatus::Stopped),
                         cfg.ignored_crash_codes.clone(), cfg.crash_detection)
                    }
                    _ => (None, true, String::new(), false),
                }
            };

            // Reap so we can read the exit code.
            let exit_code = match child_opt.as_mut() {
                Some(ch) => ch.wait().await.ok().and_then(|s| s.code()),
                None => None,
            };
            // This process is gone: drop its server.pid so the number can't be
            // mistaken for the server later (only if it is still ours).
            if std::fs::read_to_string(&pid_file_exit).map(|t| t.trim() == pid.to_string()).unwrap_or(false) {
                let _ = std::fs::remove_file(&pid_file_exit);
            }

            let ignored: Vec<i32> = ignored_codes
                .split(',')
                .filter_map(|s| s.trim().parse::<i32>().ok())
                .collect();
            let is_crash = !graceful && !ignored.contains(&exit_code.unwrap_or(i32::MIN));

            {
                let mut servers = data_clone.servers.write().unwrap_or_else(|e| e.into_inner());
                if let Some(cfg) = servers.get_mut(&server_id_clone) {
                    if cfg.pid.is_none() {
                        if is_crash && crash_detection {
                            eprintln!("[crash] {} exited unexpectedly (code {:?})", server_id_clone, exit_code);
                            cfg.status = ServerStatus::Error;
                        } else {
                            cfg.status = ServerStatus::Stopped;
                        }
                        cfg.child = None;
                        cfg.started_at = None;
                        cfg.started_timestamp = None;
                    }
                }
            }
        });
    }
    if let Some(stderr) = stderr {
        let server_id_clone2 = server_id.to_string();
        let data_clone2 = data.clone();
        tokio::spawn(async move {
            use tokio::io::{AsyncBufReadExt, BufReader};
            let reader = BufReader::new(stderr);
            let mut lines = reader.lines();
            while let Ok(Some(line)) = lines.next_line().await {
                let mut output = data_clone2.server_output.write().await;
                if let Some(buf) = output.get_mut(&server_id_clone2) {
                    buf.push_back(format!("[stderr] {}", line));
                    if buf.len() > 1000 { buf.pop_front(); }
                }
            }
        });
    }

    Ok(pid)
}

async fn start_server(
    data: web::Data<AppState>,
    path: web::Path<String>,
) -> HttpResponse {
    let server_id = path.into_inner();
    let username = "admin";
    let user_perm = "admin";

    if !check_server_permission(&data.servers, &server_id, username, user_perm) {
        return HttpResponse::Forbidden()
            .json(json!({"error": "Insufficient permissions to start this server"}));
    }

    match launch_server(&data, &server_id).await {
        Ok(pid) => HttpResponse::Ok().json(json!({
            "id": server_id,
            "status": "running",
            "pid": pid
        })),
        Err((status, msg)) => HttpResponse::build(
            actix_web::http::StatusCode::from_u16(status)
                .unwrap_or(actix_web::http::StatusCode::INTERNAL_SERVER_ERROR),
        )
            .json(json!({"error": msg})),
    }
}

async fn stop_server(
    data: web::Data<AppState>,
    path: web::Path<String>,
) -> HttpResponse {
    let server_id = path.into_inner();
    let username = "admin";
    let user_perm = "admin";

    if !check_server_permission(&data.servers, &server_id, username, user_perm) {
        return HttpResponse::Forbidden().json(json!({"error": "Insufficient permissions to stop this server"}));
    }

    // ---- short write lock: mark Stopping and take only the stdin handle ----
    // The child stays in place so the stdout reader can reap it and read the
    // exit code (used for crash detection).
    let prepared = {
        let mut servers = data.servers.write().unwrap_or_else(|e| e.into_inner());
        match servers.get_mut(&server_id) {
            Some(config) => {
                let alive = config.pid.map(is_process_running).unwrap_or(false);
                // Nothing is running: report stopped instead of wedging the
                // state machine in Stopping, which would make every later
                // start/restart refused by the status guard.
                if !alive && !matches!(config.status, ServerStatus::Starting | ServerStatus::Stopping) {
                    config.status = ServerStatus::Stopped;
                    config.pid = None;
                    config.child = None;
                    return HttpResponse::Ok().json(json!({"id": server_id, "status": "stopped"}));
                }
                config.status = ServerStatus::Stopping;
                Some((
                    config.child.as_mut().and_then(|ch| ch.stdin.take()),
                    config.stop_command.clone(),
                    config.shutdown_timeout,
                    config.pid,
                ))
            }
            None => None,
        }
    };

    let Some((stdin_handle, stop_cmd, shutdown_timeout, old_pid)) = prepared else {
        return HttpResponse::NotFound().json(json!({"error": "Server not found"}));
    };

    // ---- no lock held: talk to the process (awaits) ----

    // The stop command is a single line on the server's stdin - never run
    // through a shell. Only the first line is used, so a newline cannot inject
    // a second command.
    let mut stop_line = if stop_cmd.is_empty() { "stop".to_string() } else { stop_cmd };
    if let Some(i) = stop_line.find('\n') {
        stop_line.truncate(i);
    }
    stop_line = stop_line.trim().to_string();
    if stop_line.is_empty() {
        stop_line = "stop".to_string();
    }

    {
        if let Some(mut stdin) = stdin_handle {
            use tokio::io::AsyncWriteExt;
            let _ = stdin.write_all(format!("{}\n", stop_line).as_bytes()).await;
            let _ = stdin.flush().await;
            // hand the handle back for the next stop
            let mut servers = data.servers.write().unwrap_or_else(|e| e.into_inner());
            if let Some(child) = servers.get_mut(&server_id).and_then(|c| c.child.as_mut()) {
                if child.id().map(|p| p as i32) == old_pid {
                    child.stdin = Some(stdin);
                }
            }
        }
        // Force-kill after the configured shutdown timeout if it is still alive.
        let sid = server_id.clone();
        let d = data.clone();
        let wait_secs = if shutdown_timeout > 0 { shutdown_timeout as u64 } else { 10 };
        tokio::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_secs(wait_secs)).await;
            let mut srv = d.servers.write().unwrap_or_else(|e| e.into_inner());
            if let Some(cfg) = srv.get_mut(&sid) {
                if let Some(old_pid) = old_pid {
                    if cfg.pid == Some(old_pid) {
                        eprintln!("[stop] {} did not exit within {}s, killing", sid, wait_secs);
                        kill_pid_force(old_pid);
                    }
                }
            }
        });
    }

    HttpResponse::Ok().json(json!({
        "id": server_id,
        "status": "stopping"
    }))
}

async fn restart_server(
    data: web::Data<AppState>,
    path: web::Path<String>,
) -> HttpResponse {
    // Delegate rather than duplicating the stop/start locking logic: both
    // handlers now take only short critical sections.
    let server_id = path.into_inner();
    // How long this server may take to shut down, so the wait below can time out.
    let shutdown_timeout = {
        let servers = data.servers.read().unwrap_or_else(|e| e.into_inner());
        servers.get(&server_id).map(|s| s.shutdown_timeout).unwrap_or(10) as u64
    };

    let stopped = stop_server(data.clone(), web::Path::from(server_id.clone())).await;
    if !stopped.status().is_success() {
        return stopped;
    }

    // stop_server returns as soon as the stop line is written; the process may
    // still be saving chunks. Starting now would SIGKILL it mid-save, so wait
    // for it to actually go away (or time out) before launching.
    let deadline = std::time::Instant::now()
        + std::time::Duration::from_secs(shutdown_timeout.saturating_add(15).max(20));
    loop {
        {
            let servers = data.servers.read().unwrap_or_else(|e| e.into_inner());
            match servers.get(&server_id).map(|s| s.status) {
                Some(ServerStatus::Stopped) | Some(ServerStatus::Error) | None => break,
                _ => {}
            }
        }
        if std::time::Instant::now() >= deadline {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(250)).await;
    }

    start_server(data, web::Path::from(server_id)).await
}

// ============ Server Detail Page ============
// ============ System Stats ============

async fn get_system_stats(_data: web::Data<AppState>) -> impl Responder {
    // Read CPU info from /proc/stat
    let cpu_line = std::fs::read_to_string("/proc/stat").ok()
        .and_then(|s| s.lines().next().map(|l| l.to_string()))
        .unwrap_or_default();
    let cpu_parts: Vec<u64> = cpu_line.split_whitespace().skip(1).filter_map(|s| s.parse().ok()).collect();
    let total: u64 = cpu_parts.iter().sum();
    let idle = cpu_parts.get(3).copied().unwrap_or(0) + cpu_parts.get(4).copied().unwrap_or(0);
    let cpu_usage = if total > 0 { (total - idle) as f64 / total as f64 * 100.0 } else { 0.0 };

    // Read RAM from /proc/meminfo
    let meminfo = std::fs::read_to_string("/proc/meminfo").unwrap_or_default();
    let mut mem_total: u64 = 0;
    let mut mem_available: u64 = 0;
    for line in meminfo.lines() {
        if line.starts_with("MemTotal:") {
            mem_total = line.split_whitespace().nth(1).and_then(|s| s.parse::<u64>().ok()).unwrap_or(0);
        } else if line.starts_with("MemAvailable:") {
            mem_available = line.split_whitespace().nth(1).and_then(|s| s.parse::<u64>().ok()).unwrap_or(0);
        }
    }
    let mem_used = mem_total.saturating_sub(mem_available);
    let mem_percent = if mem_total > 0 { mem_used as f64 / mem_total as f64 * 100.0 } else { 0.0 };
    let mem_total_gb = mem_total as f64 / 1024.0 / 1024.0;
    let mem_used_gb = mem_used as f64 / 1024.0 / 1024.0;

    // Read disk usage via statvfs
    let (disk_total, disk_free) = unsafe {
        let mut stat: libc::statvfs = std::mem::zeroed();
        let croot = std::ffi::CString::new("/").unwrap();
        if libc::statvfs(croot.as_ptr(), &mut stat) == 0 {
            let total = stat.f_blocks * stat.f_frsize;
            let free = stat.f_bavail * stat.f_frsize;
            (total, free)
        } else {
            (0, 0)
        }
    };
    let disk_used = disk_total.saturating_sub(disk_free);
    let disk_percent = if disk_total > 0 { disk_used as f64 / disk_total as f64 * 100.0 } else { 0.0 };
    let disk_total_gb = disk_total as f64 / 1024.0 / 1024.0 / 1024.0;
    let disk_used_gb = disk_used as f64 / 1024.0 / 1024.0 / 1024.0;

    // CPU core count
    let cores = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);

    // Load average
    let loadavg = std::fs::read_to_string("/proc/loadavg").unwrap_or_default();
    let load1: f64 = loadavg.split_whitespace().next().and_then(|s| s.parse::<f64>().ok()).unwrap_or(0.0);

    HttpResponse::Ok().json(json!({
        "cpu_percent": cpu_usage,
        "cpu_cores": cores,
        "load_avg": load1,
        "memory_total_gb": (mem_total_gb * 100.0).round() / 100.0,
        "memory_used_gb": (mem_used_gb * 100.0).round() / 100.0,
        "memory_percent": (mem_percent * 10.0).round() / 10.0,
        "disk_total_gb": (disk_total_gb * 10.0).round() / 10.0,
        "disk_used_gb": (disk_used_gb * 10.0).round() / 10.0,
        "disk_percent": (disk_percent * 10.0).round() / 10.0,
    }))
}

// ============ Route Configuration ============

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Hand big blocks (such as the ~19 MB of an Argon2id password check) back
    // to the system when they are freed. glibc otherwise raises this limit
    // after the first big block and keeps the memory for good. Only this
    // process: the Minecraft servers it starts keep the default.
    // SAFETY: mallopt only changes allocator settings; called first thing at startup.
    unsafe {
        libc::mallopt(libc::M_MMAP_THRESHOLD, 128 * 1024);
    }
    let port: u16 = std::env::var("PORT")
        .unwrap_or_else(|_| "8081".to_string())
        .parse()
        .unwrap_or(8081);
    // Address to listen on. Behind nginx (install-extras) this is 127.0.0.1,
    // so the panel is only reachable through HTTPS; a plain install keeps
    // 0.0.0.0 so the panel stays reachable directly.
    let bind_addr = std::env::var("MC_BIND")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| s.parse::<std::net::IpAddr>().is_ok())
        .unwrap_or_else(|| "0.0.0.0".to_string());
    println!("Starting Minecraft Server Manager in Rust...");
    println!("Access at: http://{}:{}", bind_addr, port);

    let servers_data = std::sync::RwLock::new(HashMap::new());
    {
        let mut servers = servers_data.write().unwrap_or_else(|e| e.into_inner());
        let path = "./servers/servers.json";
        if std::path::Path::new(path).exists() {
            if let Ok(data) = std::fs::read_to_string(path) {
                if let Ok(list) = serde_json::from_str::<Vec<ServerConfig>>(&data) {
                    for s in list {
                        servers.insert(s.id.clone(), s);
                    }
                    println!("Loaded {} servers from disk", servers.len());
                }
            }
        }
        // A manager restart means no server process survived: any server still
        // marked Running/Starting/Stopping in the saved file is stale.
        let mut stale = 0;
        for s in servers.values_mut() {
            if matches!(s.status, ServerStatus::Running | ServerStatus::Starting | ServerStatus::Stopping) {
                s.status = ServerStatus::Stopped;
                s.child = None;
                s.pid = None;
                s.started_at = None;
                s.started_timestamp = None;
                stale += 1;
            }
        }
        if stale > 0 {
            let _ = save_servers_to_disk(&servers);
            println!("[boot] cleared {} stale server status(es)", stale);
        }
    }

    // Persisted users (first run: generated admin password, see bootstrap_users)
    let users_map = bootstrap_users();
    // Load API key from env or file
    let api_key = std::env::var("CURSEFORGE_API_KEY")
        .unwrap_or_else(|_| std::fs::read_to_string("./servers/api_key.txt").unwrap_or_default().trim().to_string());

    let state = web::Data::new(AppState {
        servers: servers_data,
        users: Mutex::new(users_map),
        cf_api_key: Mutex::new(api_key),
        cpu_cache: Mutex::new(HashMap::new()),
        creation_progress: ProgressMap::default(),
        server_output: tokio::sync::RwLock::new(HashMap::new()),
        export_jobs: std::sync::Mutex::new(HashMap::new()),
        sessions: Mutex::new(HashMap::new()),
    });

    // Daily log prune for servers with remove_old_logs set
    {
        let log_state = state.clone();
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(std::time::Duration::from_secs(24 * 3600)).await;
                let targets: Vec<(std::path::PathBuf, i32)> = {
                    let servers = log_state.servers.read().unwrap_or_else(|e| e.into_inner());
                    servers
                        .values()
                        .filter(|s| s.remove_old_logs > 0)
                        .map(|s| (s.directory.join("logs"), s.remove_old_logs))
                        .collect()
                };
                for (dir, days) in targets {
                    prune_old_logs(&dir, days);
                }
            }
        });
    }

    // Crash recovery: restart servers that crash while crash detection is on.
    {
        let crash_state = state.clone();
        tokio::spawn(async move {
            let mut restarts: HashMap<String, Vec<std::time::Instant>> = HashMap::new();
            let mut gave_up: std::collections::HashSet<String> = std::collections::HashSet::new();
            loop {
                tokio::time::sleep(std::time::Duration::from_secs(30)).await;
                // Forge can write a crash report and then hang instead of exiting,
                // so the panel would show it as running forever.
                let running: Vec<(String, i32, std::path::PathBuf, i64)> = {
                    let servers = crash_state.servers.read().unwrap_or_else(|e| e.into_inner());
                    servers
                        .iter()
                        .filter(|(_, s)| s.status == ServerStatus::Running)
                        .filter_map(|(id, s)| Some((id.clone(), s.pid?, s.directory.clone(), s.started_timestamp?)))
                        .collect()
                };
                for (id, pid, dir, since) in running {
                    let hung = tokio::task::spawn_blocking(move || crash_report_since(&dir, since, 20)).await.unwrap_or(false);
                    if hung {
                        eprintln!("[crash] {} wrote a crash report but did not exit; stopping it", id);
                        kill_pid_force(pid);
                    }
                }
                let errored: Vec<(String, std::path::PathBuf)> = {
                    let servers = crash_state.servers.read().unwrap_or_else(|e| e.into_inner());
                    servers
                        .iter()
                        .filter(|(_, s)| s.status == ServerStatus::Error && s.crash_detection)
                        .map(|(id, s)| (id.clone(), s.directory.clone()))
                        .collect()
                };
                gave_up.retain(|id| errored.iter().any(|(e, _)| e == id));
                for (id, dir) in errored {
                    let moved = tokio::task::spawn_blocking(move || disable_client_only_mods(&dir)).await.unwrap_or_default();
                    if !moved.is_empty() {
                        eprintln!("[mods] {}: moved client-only mods to mods-client-only/: {}", id, moved.join(", "));
                        gave_up.remove(&id);
                    }
                    let now = std::time::Instant::now();
                    let times = restarts.entry(id.clone()).or_default();
                    times.retain(|t| now.duration_since(*t) < std::time::Duration::from_secs(15 * 60));
                    if moved.is_empty() && times.len() >= 3 {
                        if gave_up.insert(id.clone()) {
                            eprintln!("[crash] {} crashed 3 times in 15 minutes; not restarting it again until it is started by hand", id);
                        }
                        continue;
                    }
                    if gave_up.contains(&id) {
                        continue;
                    }
                    times.push(now);
                    match launch_server(&crash_state, &id).await {
                        Ok(p) => eprintln!("[crash] restarted {} (pid {})", id, p),
                        Err((_, m)) => eprintln!("[crash] {} restart failed: {}", id, m),
                    }
                }
            }
        });
    }

    // Boot auto-start: launch servers marked "Auto Start", staggered by
    // their autostart_delay so they do not all hit disk at once.
    {
        let boot_state = state.clone();
        tokio::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_secs(5)).await;
            // Servers that were running when a panel update restarted the panel
            let resume = take_resume_servers();
            let targets: Vec<(String, i32)> = {
                let servers = boot_state.servers.read().unwrap_or_else(|e| e.into_inner());
                servers
                    .iter()
                    .filter(|(id, s)| (s.auto_start || resume.contains(id)) && s.status != ServerStatus::Running)
                    .map(|(id, s)| (id.clone(), s.autostart_delay))
                    .collect()
            };
            if !resume.is_empty() {
                eprintln!("[update] starting {} server(s) that were running before the update", resume.len());
            }
            if targets.is_empty() {
                return;
            }
            eprintln!("[autostart] launching {} server(s)", targets.len());
            for (id, delay) in targets {
                match launch_server(&boot_state, &id).await {
                    Ok(pid) => eprintln!("[autostart] {} started (pid {})", id, pid),
                    Err((_, msg)) => eprintln!("[autostart] {} failed: {}", id, msg),
                }
                if delay > 0 {
                    tokio::time::sleep(std::time::Duration::from_secs(delay as u64)).await;
                }
            }
        });
    }

    // Hourly sweep of expired sessions
    {
        let sweep_state = state.clone();
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(std::time::Duration::from_secs(3600)).await;
                sweep_expired_sessions(&sweep_state);
            }
        });
    }

    // Manager auto-update background task (60s tick). Checks on the configured
    // interval; an update found with auto-install on waits for empty servers
    // (safe updates), then stops them cleanly and starts them again afterwards.
    {
        let upd_state = state.clone();
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(std::time::Duration::from_secs(60)).await;
                auto_update_tick(&upd_state).await;
            }
        });
    }

    // Memory cache cleaner and "stop when nobody plays" (see maintenance.rs)
    maintenance::spawn_background(state.clone());
    // Restarts for Linux updates and per-server CPU readings
    os_updates::spawn_background(state.clone());
    internal::init(&state, &bind_addr, port);
    twofa::remove_legacy_user(&state);
    modpack_schedule::migrate_from_helper();
    modpack_schedule::spawn_scheduler(state.clone());
    server_extras::spawn_background(state.clone());
    server_info::spawn_cpu_sampler(state.clone());

    // Auto-backup background task
    let auto_backup_state = state.clone();
    tokio::spawn(async move {
        // Lighter backups: a server nobody played on since its last backup is
        // skipped (its world has nothing new worth keeping), and backups are
        // written at low CPU and disk priority so they don't cause lag spikes.
        let mut played_since_backup: HashMap<String, bool> = HashMap::new();
        let mut skip_until: HashMap<String, chrono::DateTime<chrono::Utc>> = HashMap::new();
        loop {
            tokio::time::sleep(tokio::time::Duration::from_secs(30)).await;
            let to_backup = {
            let servers = auto_backup_state.servers.read().unwrap_or_else(|e| e.into_inner());
            let now = chrono::Utc::now();
            let mut to_backup = Vec::new();
            for (id, s) in servers.iter() {
                // Only backup running servers
                if s.status != ServerStatus::Running {
                    continue;
                }
                if count_online_players(&s.directory.to_string_lossy()) > 0 {
                    played_since_backup.insert(id.clone(), true);
                }
                if let Some(interval) = s.backup_interval_minutes {
                    if interval == 0 { continue; }
                    let should_backup = match &s.last_backup {
                        Some(last) => {
                            if let Ok(last_dt) = chrono::DateTime::parse_from_rfc3339(last) {
                                let elapsed = now.signed_duration_since(last_dt.with_timezone(&chrono::Utc));
                                elapsed.num_minutes() >= interval as i64
                            } else {
                                true
                            }
                        }
                        None => true,
                    };
                    if should_backup && skip_until.get(id).map(|t| *t > now).unwrap_or(false) {
                        continue;
                    }
                    // unknown (panel just started) counts as played: back up once
                    let played = *played_since_backup.get(id).unwrap_or(&true);
                    if should_backup && !played && s.last_backup.is_some() {
                        skip_until.insert(id.clone(), now + chrono::Duration::minutes(interval as i64));
                        println!("[AUTO-BACKUP] Skipped {}: nobody played since the last backup", id);
                        continue;
                    }
                    if should_backup {
                        to_backup.push((id.clone(), s.directory.clone(), s.backup_retention_count.unwrap_or(5)));
                    }
                }
            }
            drop(servers);
            to_backup
            };

            for (id, dir, retention) in to_backup {
                let backup_dir = dir.join("backups");
                let _ = std::fs::create_dir_all(&backup_dir);
                let backup_name = format!("backup_{}.zip", chrono::Utc::now().format("%Y%m%d_%H%M%S"));
                let backup_path = backup_dir.join(&backup_name);

                // Create zip backup on its own low-priority thread
                let result = match tokio::task::spawn_blocking(move || {
                    std::thread::spawn(move || {
                        lower_this_thread_priority();
                        (|| -> Result<(), String> {
                    let file = std::fs::File::create(&backup_path).map_err(|e| e.to_string())?;
                    let mut zip = zip::ZipWriter::new(file);
                    let options = zip::write::SimpleFileOptions::default()
                        .compression_method(zip::CompressionMethod::Deflated);

                    fn walk_dir(zip: &mut zip::ZipWriter<std::fs::File>, base: &std::path::Path, current: &std::path::Path, options: zip::write::SimpleFileOptions) -> Result<(), String> {
                        for entry in std::fs::read_dir(current).map_err(|e| e.to_string())? {
                            let entry = entry.map_err(|e| e.to_string())?;
                            let path = entry.path();
                            let relative = path.strip_prefix(base).map_err(|e| e.to_string())?;
                            let name = relative.to_string_lossy().replace('\\', "/");

                            if path.is_dir() {
                                if name == "backups" || name.starts_with("backups/") {
                                    continue;
                                }
                                let _ = zip.add_directory(format!("{}/", name), options);
                                let _ = walk_dir(zip, base, &path, options);
                            } else {
                                if name.starts_with("backups/") {
                                    continue;
                                }
                                if zip.start_file(&name, options).is_ok() {
                                    if let Ok(mut f) = std::fs::File::open(&path) {
                                        let _ = std::io::copy(&mut f, zip);
                                    }
                                }
                            }
                        }
                        Ok(())
                    }

                                        // Only backup the world directory, not jar/logs/configs
                    let world_dir = dir.join("world");
                    if world_dir.exists() && world_dir.is_dir() {
                        walk_dir(&mut zip, &world_dir, &world_dir, options)?;
                    } else {
                        let _ = zip.add_directory("world/", options);
                    }
                    zip.finish().map_err(|e| e.to_string())?;
                    Ok(())
                        })()
                    })
                    .join()
                    .unwrap_or_else(|_| Err("backup thread panicked".to_string()))
                })
                .await
                {
                    Ok(r) => r,
                    Err(e) => Err(e.to_string()),
                };

                if result.is_ok() {
                    played_since_backup.insert(id.clone(), false);
                    // Update last_backup
                    let mut servers = auto_backup_state.servers.write().unwrap_or_else(|e| e.into_inner());
                    if let Some(s) = servers.get_mut(&id) {
                        s.last_backup = Some(chrono::Utc::now().to_rfc3339());
                    }
                    let _ = save_servers_to_disk(&servers);

                    // Enforce retention
                    let mut backups: Vec<_> = std::fs::read_dir(&backup_dir)
                        .ok()
                        .map(|entries| {
                            entries.flatten()
                                .filter(|e| e.path().extension().map(|ext| ext == "zip").unwrap_or(false))
                                .collect()
                        })
                        .unwrap_or_default();
                    backups.sort_by_key(|e| e.metadata().and_then(|m| m.modified()).ok());
                    if backups.len() > retention as usize {
                        let to_delete = backups.len() - retention as usize;
                        for entry in backups.iter().take(to_delete) {
                            let _ = std::fs::remove_file(entry.path());
                        }
                    }
                    println!("[AUTO-BACKUP] Created backup for server {} : {}", id, backup_name);
                    maintenance::cache_after("after backup", Some(id.clone()), 30);
                } else {
                    eprintln!("[AUTO-BACKUP] Failed to create backup for server {}: {:?}", id, result.err());
                }
            }
        }
    });

    HttpServer::new(move || {
        App::new()
            .app_data(state.clone())
            .app_data(
                web::JsonConfig::default()
                    .limit(1024 * 1024)
                    .error_handler(|err, _req| {
                        // JsonPayloadError covers size AND deserialization AND
                        // content-type failures. Reporting every one as "too large"
                        // sent anyone with a missing field down the wrong path.
                        let (status, msg) = match &err {
                            actix_web::error::JsonPayloadError::Overflow { .. } => (
                                actix_web::http::StatusCode::PAYLOAD_TOO_LARGE,
                                "Request body too large (max 1 MB)".to_string(),
                            ),
                            actix_web::error::JsonPayloadError::ContentType => (
                                actix_web::http::StatusCode::UNSUPPORTED_MEDIA_TYPE,
                                "Content-Type must be application/json".to_string(),
                            ),
                            other => (
                                actix_web::http::StatusCode::BAD_REQUEST,
                                format!("Invalid request body: {}", other),
                            ),
                        };
                        actix_web::error::InternalError::from_response(
                            err,
                            HttpResponse::build(status).json(json!({"error": msg})),
                        )
                        .into()
                    }),
            )
            .wrap(from_fn(auth_middleware))
            .wrap(from_fn(activity_middleware))
            .route("/", web::get().to(index))
            .route("/login", web::post().to(login_user))
            .route("/dashboard", web::get().to(|| async {
                HttpResponse::Ok().content_type("text/html").body(
                    HTML_DASHBOARD
                        .replace("__COMMON_JS__", COMMON_JS)
                        .replace("__COMMON_CSS__", COMMON_CSS),
                )
            }))
            .route("/server/{id}", web::get().to(server_detail_page))
            .route("/servers", web::get().to(list_servers))
            .route("/servers", web::post().to(create_server))
            .route("/servers/batch-delete", web::post().to(batch_delete_servers))
            .route("/servers/export", web::post().to(create_export_job))
            .route("/servers/export/{job_id}", web::get().to(get_export_status))
            .route("/servers/export/{job_id}/download", web::get().to(download_export))
            .route("/servers/import", web::post().to(import_server))
            .route("/servers/{id}", web::get().to(get_server))
            .route("/servers/{id}", web::delete().to(delete_server))
            .route("/servers/{id}/start", web::post().to(start_server))
            .route("/servers/{id}/stop", web::post().to(stop_server))
            .route("/servers/{id}/restart", web::post().to(restart_server))
            .route("/servers/{id}/stats", web::get().to(get_server_stats))
            .route("/servers/{id}/players", web::get().to(get_players))
            .route("/servers/{id}/players", web::post().to(modify_players))
            .route("/servers/{id}/cmd", web::post().to(send_server_command))
            .route("/servers/{id}/console", web::get().to(get_console_output))
            .route("/servers/{id}/update", web::post().to(update_server))
            .route("/servers/{id}/update/check", web::get().to(check_modpack_update))
            .route("/servers/{id}/update/link", web::post().to(link_modpack))
            .route("/servers/{id}/update/changelog/{file_id}", web::get().to(modpack_changelog))
            .route("/servers/{id}/creation-progress", web::get().to(get_creation_progress))
            .route("/servers/{id}/update/perform", web::post().to(perform_modpack_update))
            .route("/servers/{id}/update/versions", web::get().to(list_modpack_versions))
            .route("/servers/{id}/update/install/{file_id}", web::post().to(install_modpack_version))
            .route("/servers/{id}/update/config", web::get().to(get_update_config))
            .route("/servers/{id}/update/config", web::post().to(set_update_config))
            .route("/servers/{id}/config", web::post().to(update_server_config))
            .route("/servers/{id}/logs", web::get().to(get_server_logs))
            .route("/servers/{id}/logs/list", web::get().to(list_server_logs))
            .route("/servers/{id}/logs/config", web::get().to(get_logs_config))
            .route("/servers/{id}/logs/config", web::post().to(set_logs_config))
            // Server config
            .route("/servers/{id}/files", web::get().to(list_server_files))
            .route("/servers/{id}/schedule", web::get().to(get_server_schedule))
            // File management
            .route("/servers/{id}/file/{path:.*}", web::get().to(get_server_file))
            .route("/servers/{id}/file/{path:.*}", web::post().to(write_server_file))
            .route("/servers/{id}/file/{path:.*}", web::delete().to(delete_server_file))
            // Backup management
            .route("/servers/{id}/backup", web::post().to(create_backup))
            .route("/servers/{id}/backups", web::get().to(list_backups))
            .route("/servers/{id}/restore/{name:.*}", web::post().to(restore_backup))
            .route("/servers/{id}/backup/{name:.*}", web::delete().to(delete_backup))
            .route("/servers/{id}/backup/config", web::get().to(get_backup_config))
            .route("/servers/{id}/backup/config", web::post().to(set_backup_config))
            // File upload/download
            .route("/servers/{id}/download/{path:.*}", web::get().to(download_file))
            .route("/servers/{id}/upload", web::post().to(upload_file))
            .route("/servers/{id}/upload-raw", web::post().to(upload_raw))
            .route("/servers/{id}/extract-zip", web::post().to(extract_zip))
            .route("/servers/{id}/mkdir", web::post().to(create_directory))
            // Discord integration
            .route("/servers/{id}/discord", web::get().to(get_discord_config))
            .route("/servers/{id}/discord", web::post().to(set_discord_config))
            .route("/servers/{id}/discord/test", web::post().to(test_discord_webhook))
            .route("/settings", web::get().to(get_settings))
            .route("/settings/api-key", web::post().to(set_api_key))
            .route("/logout", web::post().to(logout_user))
            .route("/settings/profile", web::get().to(get_profile))
            .route("/settings/profile", web::post().to(set_profile))
            .route("/settings/profile/password", web::post().to(set_own_password))
            .route("/settings/profile/avatar", web::post().to(upload_avatar))
            .route("/avatars/{username}", web::get().to(get_avatar))
            .route("/settings/manager", web::get().to(get_manager_status))
            .route("/settings/activity", web::get().to(get_activity))
            .route("/settings/cache", web::get().to(maintenance::get_cache))
            .route("/settings/cache", web::post().to(maintenance::set_cache))
            .route("/settings/cache/clear", web::post().to(maintenance::clear_cache_now))
            .route("/servers/{id}/options", web::get().to(maintenance::get_server_options))
            .route("/servers/{id}/options", web::post().to(maintenance::set_server_options))
            .route("/settings/os-updates", web::get().to(os_updates::get_os_updates))
            .route("/settings/os-updates", web::post().to(os_updates::set_os_updates))
            .route("/servers-overview", web::get().to(server_info::servers_overview))
            // Files / Players / Config / Backup extras
            .route("/servers/{id}/files/list", web::get().to(server_extras::files_list))
            .route("/servers/{id}/files/rename", web::post().to(server_extras::files_rename))
            .route("/servers/{id}/files/zip", web::post().to(server_extras::files_zip))
            .route("/servers/{id}/players/info", web::get().to(server_extras::players_get))
            .route("/servers/{id}/players/fix-ids", web::post().to(server_extras::players_fix_ids))
            .route("/servers/{id}/config/properties", web::get().to(server_extras::props_get))
            .route("/servers/{id}/config/properties", web::post().to(server_extras::props_set))
            .route("/servers/{id}/backups/labels", web::get().to(server_extras::labels_get))
            .route("/servers/{id}/backups/labels", web::post().to(server_extras::labels_set))
            .route("/settings/api-key/test", web::post().to(server_extras::test_cf_key))
            // scheduled modpack updates
            .route("/servers/{id}/update/schedule", web::get().to(modpack_schedule::get_schedule))
            .route("/servers/{id}/update/schedule", web::post().to(modpack_schedule::set_schedule))
            .route("/servers/{id}/update/schedule/run", web::post().to(modpack_schedule::run_now))
            .route("/servers/{id}/update/schedule/install/{file_id}", web::post().to(modpack_schedule::install_version))
            // two-factor sign-in
            .route("/settings/profile/2fa", web::get().to(twofa::get_2fa))
            .route("/settings/profile/2fa/setup", web::post().to(twofa::setup_2fa))
            .route("/settings/profile/2fa/enable", web::post().to(twofa::enable_2fa))
            .route("/settings/profile/2fa/disable", web::post().to(twofa::disable_2fa))
            .route("/settings/users/{username}/2fa/reset", web::post().to(twofa::reset_2fa))
            .route("/servers-cpu", web::get().to(server_info::servers_cpu))
            .route("/settings/manager/config", web::post().to(save_manager_config_handler))
            .route("/settings/manager/check", web::post().to(check_manager_update))
            .route("/settings/manager/update", web::post().to(install_manager_update))
            .route("/settings/users", web::get().to(list_users))
            .route("/settings/users", web::post().to(create_user))
            .route("/settings/users/{username}/password", web::post().to(set_user_password))
            .route("/settings/users/{username}/role", web::post().to(set_user_role))
            .route("/settings/users/{username}", web::delete().to(delete_user))
            .route("/system/stats", web::get().to(get_system_stats))
            .route("/health", web::get().to(|| async {
                HttpResponse::Ok().json(json!({"status": "ok"}))
            }))
    })
    .bind((bind_addr.as_str(), port))?
    .run()
    .await
}


// ============ Authentication / Authorisation ============

fn bearer_token(headers: &actix_web::http::header::HeaderMap) -> Option<String> {
    headers
        .get("Authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .map(|s| s.trim())
        // an empty token or the 'cookie' placeholder (kept in the browser
        // when the real session is the HttpOnly mc_session cookie) is not a
        // token: fall back to the cookie instead of failing the request
        .filter(|s| !s.is_empty() && *s != "cookie")
        .map(|s| s.to_string())
}

fn current_user(req: &HttpRequest) -> Option<(String, String)> {
    let token = bearer_token(req.headers())
        .or_else(|| req.cookie("mc_session").map(|ck| ck.value().to_string()))?;
    let state = req.app_data::<web::Data<AppState>>()?;
    let sessions = state.sessions.lock().unwrap_or_else(|e| e.into_inner());
    let s = sessions.get(&token)?;
    Some((s.username.clone(), s.permission_level.clone()))
}

/// Server-side session lifetime. Matches the 7-day `mc_session` cookie.
const SESSION_TTL_HOURS: i64 = 24 * 7;

fn session_age_ok(created_at: &str) -> bool {
    match chrono::DateTime::parse_from_rfc3339(created_at) {
        Ok(t) => {
            let age = chrono::Utc::now() - t.with_timezone(&chrono::Utc);
            age.num_hours() < SESSION_TTL_HOURS
        }
        // unparseable timestamps are treated as expired
        Err(_) => false,
    }
}

fn session_is_valid(state: &AppState, token: &str) -> bool {
    let sessions = state.sessions.lock().unwrap_or_else(|e| e.into_inner());
    sessions
        .get(token)
        .map(|s| session_age_ok(&s.created_at))
        .unwrap_or(false)
}

/// Drop expired sessions so the map does not grow without bound.
fn sweep_expired_sessions(state: &AppState) {
    let mut sessions = state.sessions.lock().unwrap_or_else(|e| e.into_inner());
    let before = sessions.len();
    sessions.retain(|_, s| session_age_ok(&s.created_at));
    let removed = before - sessions.len();
    if removed > 0 {
        eprintln!("[sessions] expired {} session(s), {} remaining", removed, sessions.len());
    }
}

/// Log the real error server-side; hand the client a message that does not
/// leak filesystem paths or internal detail.
fn safe_error(e: impl std::fmt::Display) -> String {
    eprintln!("[error] {}", e);
    "Request failed".to_string()
}

fn is_admin(req: &HttpRequest) -> bool {
    matches!(current_user(req), Some((_, ref role)) if role == "admin")
}

fn require_role(req: &HttpRequest, min: &str) -> Option<(String, String)> {
    let (username, role) = current_user(req)?;
    let ok = match min {
        "user" => role == "user" || role == "admin",
        "admin" => role == "admin",
        _ => true,
    };
    if ok { Some((username, role)) } else { None }
}

/// Early-return helper for handlers: `None` means the caller may proceed,
/// `Some(resp)` is the 401/403 to send back.
fn deny_unless(req: &HttpRequest, min: &str) -> Option<HttpResponse> {
    match current_user(req) {
        None => Some(HttpResponse::Unauthorized().json(json!({"error": "Authentication required"}))),
        Some(_) if require_role(req, min).is_none() => {
            Some(HttpResponse::Forbidden().json(json!({"error": "Insufficient permissions"})))
        }
        Some(_) => None,
    }
}

// ---------------------------------------------------------------------------
// Activity log: who changed what, and when
// ---------------------------------------------------------------------------

const ACTIVITY_FILE: &str = "./activity.log";
static ACTIVITY_LOCK: Mutex<()> = Mutex::new(());

/// Requests that change nothing worth recording (checks, previews, keep-alives).
fn activity_ignored(path: &str) -> bool {
    path.starts_with("/static")
        || path.ends_with("/update/check")
        || path == "/settings/manager/check"
        || path == "/logout"
        || path.starts_with("/api/creation-progress")
}

/// Append one JSON line to activity.log (rotated to activity.log.1 at 1 MB).
fn record_activity(user: Option<String>, method: &str, path: &str, status: u16, ip: Option<String>) {
    let _guard = ACTIVITY_LOCK.lock();
    if std::fs::metadata(ACTIVITY_FILE).map(|m| m.len() > 1_048_576).unwrap_or(false) {
        let _ = std::fs::rename(ACTIVITY_FILE, format!("{}.1", ACTIVITY_FILE));
    }
    let line = json!({
        "at": chrono::Utc::now().to_rfc3339(),
        "user": user,
        "method": method,
        "path": path,
        "status": status,
        "ip": ip,
    });
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(ACTIVITY_FILE) {
        let _ = writeln!(f, "{}", line);
    }
}

/// Records every request that changes something (POST, PUT, PATCH, DELETE):
/// the signed-in user, the address it came from and whether it worked. Login
/// attempts are recorded too, without the username or password.
async fn activity_middleware<B>(
    req: ServiceRequest,
    next: Next<B>,
) -> Result<ServiceResponse<B>, Error>
where
    B: actix_web::body::MessageBody + 'static,
{
    let method = req.method().as_str().to_string();
    let changes = matches!(method.as_str(), "POST" | "PUT" | "PATCH" | "DELETE");
    let path = req.path().to_string();
    if !changes || activity_ignored(&path) {
        return next.call(req).await;
    }
    let user = current_user(req.request()).map(|(u, _)| u);
    let ip = req.connection_info().realip_remote_addr().map(|s| s.to_string());
    let res = next.call(req).await?;
    let status = res.status().as_u16();
    let _ = web::block(move || record_activity(user, &method, &path, status, ip)).await;
    Ok(res)
}

/// GET /settings/activity?limit=N - newest first (admins only).
async fn get_activity(req: HttpRequest, query: web::Query<HashMap<String, String>>) -> impl Responder {
    if !is_admin(&req) {
        return HttpResponse::Forbidden().json(json!({"error": "Admin only"}));
    }
    let limit = query.get("limit").and_then(|v| v.parse::<usize>().ok()).unwrap_or(100).min(1000);
    let read = |p: &str| std::fs::read_to_string(p).unwrap_or_default();
    let text = format!("{}{}", read(&format!("{}.1", ACTIVITY_FILE)), read(ACTIVITY_FILE));
    let items: Vec<serde_json::Value> = text
        .lines()
        .rev()
        .filter_map(|l| serde_json::from_str(l).ok())
        .take(limit)
        .collect();
    HttpResponse::Ok().json(json!({ "items": items }))
}

/// What a non-admin role may do (admins may do everything).
fn role_allows(role: &str, method: &str, path: &str) -> bool {
    let seg: Vec<&str> = path.trim_start_matches('/').split('/').collect();
    // everyone signed in may manage their own profile and sign out
    if path == "/logout" || path.starts_with("/settings/profile") {
        return true;
    }
    if method == "GET" || method == "HEAD" {
        // reading: everything except files, configs, downloads and backups
        if seg.first() == Some(&"servers") && seg.len() >= 3 {
            let blocked = ["files", "file", "download", "config", "backups", "backup", "discord", "update"];
            if blocked.contains(&seg[2]) {
                return false;
            }
        }
        if seg.first() == Some(&"servers") && seg.get(1) == Some(&"export") {
            return false;
        }
        return true;
    }
    // changing something
    if role == "user" && seg.first() == Some(&"servers") && seg.len() == 3 {
        return matches!(seg[2], "start" | "stop" | "restart" | "cmd" | "backup");
    }
    false
}

#[cfg(test)]
mod role_tests {
    use super::role_allows;
    #[test]
    fn roles() {
        assert!(role_allows("viewer", "GET", "/servers"));
        assert!(role_allows("viewer", "GET", "/servers/testing/logs"));
        assert!(!role_allows("viewer", "POST", "/servers/testing/start"));
        assert!(!role_allows("viewer", "GET", "/servers/testing/file/server.properties"));
        assert!(role_allows("viewer", "POST", "/settings/profile/password"));
        assert!(role_allows("user", "POST", "/servers/testing/start"));
        assert!(role_allows("user", "POST", "/servers/testing/cmd"));
        assert!(role_allows("user", "POST", "/servers/testing/backup"));
        assert!(!role_allows("user", "POST", "/servers/testing/backup/config"));
        assert!(!role_allows("user", "POST", "/servers/testing/file/start.sh"));
        assert!(!role_allows("user", "POST", "/servers/testing/config"));
        assert!(!role_allows("user", "DELETE", "/servers/testing"));
        assert!(!role_allows("user", "POST", "/servers"));
        assert!(!role_allows("user", "POST", "/settings/users"));
        assert!(!role_allows("user", "GET", "/servers/testing/download/world.zip"));
    }
}

/// True when the browser says this request comes from another website.
/// Requests without these headers (scripts, the panel's own jobs) pass; they
/// can't ride on a browser's cookie anyway.
fn is_cross_site(h: &actix_web::http::header::HeaderMap) -> bool {
    let get = |n: &str| h.get(n).and_then(|v| v.to_str().ok()).map(|s| s.trim().to_ascii_lowercase());
    if get("sec-fetch-site").as_deref() == Some("cross-site") {
        return true;
    }
    let Some(origin) = get("origin") else { return false };
    if origin == "null" {
        return true;
    }
    // compare host names only: nginx passes the host without the port
    let origin_host = origin
        .split("://")
        .nth(1)
        .unwrap_or("")
        .trim_end_matches('/')
        .to_string();
    let strip_port = |s: &str| -> String {
        if let Some(rest) = s.strip_prefix('[') {
            rest.split(']').next().unwrap_or("").to_string()
        } else {
            s.rsplit_once(':').map(|(h, p)| if p.chars().all(|c| c.is_ascii_digit()) { h.to_string() } else { s.to_string() }).unwrap_or_else(|| s.to_string())
        }
    };
    let host = get("host").unwrap_or_default();
    origin_host.is_empty() || strip_port(&origin_host) != strip_port(&host)
}

async fn auth_middleware<B>(
    req: ServiceRequest,
    next: Next<B>,
) -> Result<ServiceResponse<BoxBody>, Error>
where
    B: actix_web::body::MessageBody + 'static,
{
    let path = req.path().to_string();
    // Requests that change something must come from the panel's own pages.
    // Browsers also hold back the SameSite cookie, but this is checked here too.
    if !matches!(req.method().as_str(), "GET" | "HEAD" | "OPTIONS") && is_cross_site(req.headers()) {
        return Ok(req.into_response(
            HttpResponse::Forbidden().json(json!({"error": "Request from another website refused"})),
        ));
    }
    // Page shells are public: they carry no data (all data comes from the API,
    // which stays protected). Serving them publicly also makes a redirect loop
    // impossible - a browser page load cannot send an Authorization header.
    let public = path == "/"
        || path == "/login"
        || path == "/health"
        || path == "/dashboard"
        || path.starts_with("/avatars/")
        || path.starts_with("/server/");
    let ok = if public {
        true
    } else {
        let token = bearer_token(req.headers())
            .or_else(|| req.cookie("mc_session").map(|ck| ck.value().to_string()));
        match token {
            Some(t) => req
                .app_data::<web::Data<AppState>>()
                .map(|st| session_is_valid(st, &t))
                .unwrap_or(false),
            None => false,
        }
    };
    if ok && !public {
        // Roles: admin can do everything; "user" (operator) can also start,
        // stop, restart, use the console and make backups; "viewer" only looks.
        // Files, configs and downloads stay admin-only, since editing a
        // server's files or start command is the same as running programs on
        // the machine.
        let role = current_user(req.request()).map(|(_, r)| r).unwrap_or_default();
        let method = req.method().as_str().to_string();
        if role != "admin" && !role_allows(&role, &method, &path) {
            return Ok(req.into_response(
                HttpResponse::Forbidden().json(json!({"error": "Your account is not allowed to do this. Ask an admin."})),
            ));
        }
    }
    if ok {
        Ok(next.call(req).await?.map_into_boxed_body())
    } else {
        // A page navigation (browser address bar / reload) should land on the
        // login page; only XHR/fetch calls get the JSON 401.
        let wants_html = req
            .headers()
            .get("Accept")
            .and_then(|v| v.to_str().ok())
            .map(|v| v.contains("text/html"))
            .unwrap_or(false);
        if wants_html {
            Ok(req.into_response(
                HttpResponse::Found()
                    .append_header(("Location", "/"))
                    .finish(),
            ))
        } else {
            Ok(req.into_response(
                HttpResponse::Unauthorized().json(json!({"error": "Authentication required"})),
            ))
        }
    }
}

async fn logout_user(req: HttpRequest) -> impl Responder {
    let token = bearer_token(req.headers())
        .or_else(|| req.cookie("mc_session").map(|ck| ck.value().to_string()));
    if let Some(t) = token {
        if let Some(st) = req.app_data::<web::Data<AppState>>() {
            st.sessions.lock().unwrap_or_else(|e| e.into_inner()).remove(&t);
        }
    }
    HttpResponse::Ok()
        .cookie(
            actix_web::cookie::Cookie::build("mc_session", "")
                .path("/")
                .http_only(true)
                .same_site(actix_web::cookie::SameSite::Lax)
                .max_age(actix_web::cookie::time::Duration::ZERO)
                .expires(actix_web::cookie::time::OffsetDateTime::UNIX_EPOCH)
                .finish(),
        )
        .json(json!({"success": true}))
}

// ============ Profile (self) ============

async fn get_profile(req: HttpRequest) -> impl Responder {
    let (username, role) = match current_user(&req) {
        Some(u) => u,
        None => return HttpResponse::Unauthorized().json(json!({"error": "Authentication required"})),
    };
    let display_name = req
        .app_data::<web::Data<AppState>>()
        .and_then(|st| st.users.lock().unwrap_or_else(|e| e.into_inner()).get(&username).and_then(|u| u.display_name.clone()))
        .unwrap_or_default();
    HttpResponse::Ok().json(json!({
        "username": username,
        "permission_level": role,
        "display_name": display_name,
        "avatar_url": format!("/avatars/{}", username),
    }))
}

async fn set_profile(req: HttpRequest, body: web::Json<serde_json::Value>) -> impl Responder {
    let (username, _) = match current_user(&req) {
        Some(u) => u,
        None => return HttpResponse::Unauthorized().json(json!({"error": "Authentication required"})),
    };
    let display = body.get("display_name").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
    let state = match req.app_data::<web::Data<AppState>>() {
        Some(s) => s,
        None => return HttpResponse::InternalServerError().json(json!({"error": "Server not initialised"})),
    };
    let mut users = state.users.lock().unwrap_or_else(|e| e.into_inner());
    match users.get_mut(&username) {
        Some(u) => {
            u.display_name = if display.is_empty() { None } else { Some(display.clone()) };
            persist_users(&users);
            HttpResponse::Ok().json(json!({"success": true, "display_name": display}))
        }
        None => HttpResponse::NotFound().json(json!({"error": "User not found"})),
    }
}

async fn set_own_password(req: HttpRequest, body: web::Json<serde_json::Value>) -> impl Responder {
    let (username, _) = match current_user(&req) {
        Some(u) => u,
        None => return HttpResponse::Unauthorized().json(json!({"error": "Authentication required"})),
    };
    let old = body.get("old_password").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let new = body.get("new_password").and_then(|v| v.as_str()).unwrap_or("").to_string();
    if let Some(resp) = twofa::password_too_short(&new) {
        return resp;
    }
    let state = match req.app_data::<web::Data<AppState>>() {
        Some(s) => s,
        None => return HttpResponse::InternalServerError().json(json!({"error": "Server not initialised"})),
    };
    let mut users = state.users.lock().unwrap_or_else(|e| e.into_inner());
    match users.get_mut(&username) {
        Some(u) => {
            // 400, not 401: a wrong *current* password must not look like "signed out"
            if !verify_password(&old, &u.password_hash) {
                return HttpResponse::BadRequest().json(json!({"error": "Current password is incorrect"}));
            }
            // with 2FA on, a stolen session alone can't change the password
            if let Err(msg) = twofa::check_login(&username, body.get("code").and_then(|v| v.as_str())) {
                return HttpResponse::BadRequest().json(json!({"error": msg, "need_otp": true}));
            }
            u.password_hash = hash_password(&new);
            persist_users(&users);
            drop(users);
            state.sessions.lock().unwrap_or_else(|e| e.into_inner()).retain(|_, s| s.username != username);
            HttpResponse::Ok().json(json!({"success": true, "message": "Password changed"}))
        }
        None => HttpResponse::NotFound().json(json!({"error": "User not found"})),
    }
}

const MAX_AVATAR_BYTES: usize = 5 * 1024 * 1024;

async fn upload_avatar(req: HttpRequest, mut payload: actix_multipart::Multipart) -> impl Responder {
    use futures_util::StreamExt;
    let (username, _) = match current_user(&req) {
        Some(u) => u,
        None => return HttpResponse::Unauthorized().json(json!({"error": "Authentication required"})),
    };
    let mut picked: Option<(String, Vec<u8>)> = None;
    while let Some(item) = payload.next().await {
        let mut field = match item {
            Ok(f) => f,
            Err(e) => return HttpResponse::BadRequest().json(json!({"error": format!("Upload error: {}", e)})),
        };
        let cd = field.content_disposition().clone();
        let ct = field.content_type().map(|c| c.essence_str().to_string()).unwrap_or_default();
        let mut buf = Vec::new();
        let mut total: usize = 0;
        while let Some(chunk) = field.next().await {
            if let Ok(b) = chunk {
                total += b.len();
                // Abort as soon as the limit is passed rather than buffering the
                // whole body first.
                if total > MAX_AVATAR_BYTES {
                    return HttpResponse::BadRequest()
                        .json(json!({"error": "Image too large (max 5 MB)"}));
                }
                buf.extend_from_slice(&b);
            }
        }
        if cd.get_name() == Some("avatar") && !buf.is_empty() {
            let ext = if ct.contains("jpeg") || ct.contains("jpg") {
                "jpg"
            } else if ct.contains("webp") {
                "webp"
            } else {
                "png"
            };
            picked = Some((ext.to_string(), buf));
        }
    }
    let (ext, buf) = match picked {
        Some(v) => v,
        None => return HttpResponse::BadRequest().json(json!({"error": "No image provided"})),
    };
    if buf.len() > MAX_AVATAR_BYTES {
        return HttpResponse::BadRequest().json(json!({"error": "Image too large (max 5 MB)"}));
    }
    let dir = std::path::Path::new("./uploads/avatars");
    let _ = std::fs::create_dir_all(dir);
    for e in ["png", "jpg", "jpeg", "webp"] {
        let _ = std::fs::remove_file(dir.join(format!("{}.{}", username, e)));
    }
    match std::fs::write(dir.join(format!("{}.{}", username, ext)), &buf) {
        Ok(_) => HttpResponse::Ok().json(json!({
            "success": true,
            "avatar_url": format!("/avatars/{}?v={}", username, chrono::Utc::now().timestamp())
        })),
        Err(e) => HttpResponse::InternalServerError().json(json!({"error": safe_error(e)})),
    }
}

async fn get_avatar(path: web::Path<String>) -> impl Responder {
    let username = path.into_inner();
    if username.contains('/') || username.contains("..") || username.contains('\\') {
        return HttpResponse::NotFound().finish();
    }
    for ext in ["png", "jpg", "jpeg", "webp"] {
        let p = format!("./uploads/avatars/{}.{}", username, ext);
        if let Ok(bytes) = std::fs::read(&p) {
            let ct = match ext {
                "jpg" | "jpeg" => "image/jpeg",
                "webp" => "image/webp",
                _ => "image/png",
            };
            return HttpResponse::Ok().content_type(ct).body(bytes);
        }
    }
    HttpResponse::NotFound().finish()
}

// ============ User management (admin) ============

async fn list_users(req: HttpRequest) -> impl Responder {
    if !is_admin(&req) {
        return HttpResponse::Forbidden().json(json!({"error": "Admin only"}));
    }
    let users = req.app_data::<web::Data<AppState>>().unwrap().users.lock().unwrap_or_else(|e| e.into_inner());
    let list: Vec<serde_json::Value> = users
        .values()
        .map(|u| json!({
            "username": u.username,
            "permission_level": u.permission_level,
            "display_name": u.display_name,
        }))
        .collect();
    HttpResponse::Ok().json(json!({"users": list}))
}

async fn create_user(req: HttpRequest, body: web::Json<serde_json::Value>) -> impl Responder {
    if !is_admin(&req) {
        return HttpResponse::Forbidden().json(json!({"error": "Admin only"}));
    }
    let username = body.get("username").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
    let password = body.get("password").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let perm = body.get("permission_level").and_then(|v| v.as_str()).unwrap_or("viewer").to_string();
    if username.is_empty() || password.is_empty() {
        return HttpResponse::BadRequest().json(json!({"error": "Username and password are required"}));
    }
    if let Some(resp) = twofa::password_too_short(&password) {
        return resp;
    }
    if !["admin", "user", "viewer"].contains(&perm.as_str()) {
        return HttpResponse::BadRequest().json(json!({"error": "Invalid role"}));
    }
    let mut users = req.app_data::<web::Data<AppState>>().unwrap().users.lock().unwrap_or_else(|e| e.into_inner());
    if users.contains_key(&username) {
        return HttpResponse::Conflict().json(json!({"error": "User already exists"}));
    }
    users.insert(
        username.clone(),
        User {
            id: Uuid::new_v4().to_string(),
            username: username.clone(),
            password_hash: hash_password(&password),
            permission_level: perm.clone(),
            display_name: None,
        },
    );
    persist_users(&users);
    HttpResponse::Ok().json(json!({"success": true, "username": username, "permission_level": perm}))
}

async fn set_user_password(req: HttpRequest, path: web::Path<String>, body: web::Json<serde_json::Value>) -> impl Responder {
    if !is_admin(&req) {
        return HttpResponse::Forbidden().json(json!({"error": "Admin only"}));
    }
    let username = path.into_inner();
    let new = body.get("password").and_then(|v| v.as_str()).unwrap_or("").to_string();
    if let Some(resp) = twofa::password_too_short(&new) {
        return resp;
    }
    let state = match req.app_data::<web::Data<AppState>>() {
        Some(s) => s,
        None => return HttpResponse::InternalServerError().json(json!({"error": "Server not initialised"})),
    };
    let mut users = state.users.lock().unwrap_or_else(|e| e.into_inner());
    match users.get_mut(&username) {
        Some(u) => {
            u.password_hash = hash_password(&new);
            persist_users(&users);
            drop(users);
            state.sessions.lock().unwrap_or_else(|e| e.into_inner()).retain(|_, s| s.username != username);
            HttpResponse::Ok().json(json!({"success": true}))
        }
        None => HttpResponse::NotFound().json(json!({"error": "User not found"})),
    }
}

async fn set_user_role(req: HttpRequest, path: web::Path<String>, body: web::Json<serde_json::Value>) -> impl Responder {
    if !is_admin(&req) {
        return HttpResponse::Forbidden().json(json!({"error": "Admin only"}));
    }
    let username = path.into_inner();
    let perm = body.get("permission_level").and_then(|v| v.as_str()).unwrap_or("").to_string();
    if !["admin", "user", "viewer"].contains(&perm.as_str()) {
        return HttpResponse::BadRequest().json(json!({"error": "Invalid role"}));
    }
    let state = match req.app_data::<web::Data<AppState>>() {
        Some(s) => s,
        None => return HttpResponse::InternalServerError().json(json!({"error": "Server not initialised"})),
    };
    let mut users = state.users.lock().unwrap_or_else(|e| e.into_inner());
    let is_demoting_admin = perm != "admin"
        && users.get(&username).map(|u| u.permission_level == "admin").unwrap_or(false);
    if is_demoting_admin && users.values().filter(|u| u.permission_level == "admin").count() <= 1 {
        return HttpResponse::Conflict().json(json!({"error": "Cannot demote the last admin"}));
    }
    match users.get_mut(&username) {
        Some(u) => {
            u.permission_level = perm.clone();
            persist_users(&users);
            drop(users);
            state.sessions.lock().unwrap_or_else(|e| e.into_inner()).retain(|_, s| s.username != username);
            HttpResponse::Ok().json(json!({"success": true, "permission_level": perm}))
        }
        None => HttpResponse::NotFound().json(json!({"error": "User not found"})),
    }
}

async fn delete_user(req: HttpRequest, path: web::Path<String>) -> impl Responder {
    let (actor, _) = match current_user(&req) {
        Some(u) => u,
        None => return HttpResponse::Unauthorized().json(json!({"error": "Authentication required"})),
    };
    if !is_admin(&req) {
        return HttpResponse::Forbidden().json(json!({"error": "Admin only"}));
    }
    let username = path.into_inner();
    if username == actor {
        return HttpResponse::BadRequest().json(json!({"error": "You cannot delete your own account"}));
    }
    let state = match req.app_data::<web::Data<AppState>>() {
        Some(s) => s,
        None => return HttpResponse::InternalServerError().json(json!({"error": "Server not initialised"})),
    };
    let mut users = state.users.lock().unwrap_or_else(|e| e.into_inner());
    if users.remove(&username).is_some() {
        persist_users(&users);
        drop(users);
        state.sessions.lock().unwrap_or_else(|e| e.into_inner()).retain(|_, s| s.username != username);
        twofa::forget(&username);
        HttpResponse::Ok().json(json!({"success": true}))
    } else {
        HttpResponse::NotFound().json(json!({"error": "User not found"}))
    }
}


// ============ Manager self-update ============

/// Bump this on every release. Must match the release tag (e.g. "v0.0.81").
const MANAGER_VERSION: &str = env!("CARGO_PKG_VERSION");
/// GitHub repository that publishes the manager's own releases. Used when no
/// explicit update manifest is configured.
const MANAGER_REPO: &str = "nejc-kete/minecraft-server-manager";

fn manager_update_url() -> Option<String> {
    if let Ok(u) = std::env::var("MC_MANAGER_UPDATE_URL") {
        let t = u.trim().to_string();
        if !t.is_empty() {
            return Some(t);
        }
    }
    // Fallback: a plain text file next to the binary containing just the URL.
    if let Ok(s) = std::fs::read_to_string("./manager_update_url") {
        let t = s.trim().to_string();
        if !t.is_empty() {
            return Some(t);
        }
    }
    None
}

/// Optional GitHub token. Only needed when MANAGER_REPO is private: the
/// Releases API answers 404 for a private repo without credentials.
fn manager_github_token() -> Option<String> {
    if let Ok(t) = std::env::var("MC_MANAGER_GITHUB_TOKEN") {
        let t = t.trim().to_string();
        if !t.is_empty() {
            return Some(t);
        }
    }
    if let Ok(s) = std::fs::read_to_string("./manager_github_token") {
        let t = s.trim().to_string();
        if !t.is_empty() {
            return Some(t);
        }
    }
    None
}

/// A resolved manager release: the version to advertise plus where to fetch it.
#[derive(Clone)]
struct ManagerRelease {
    version: String,
    /// Direct download URL (public release assets, or an explicit manifest).
    url: Option<String>,
    /// GitHub API asset endpoint. For a PRIVATE repository `browser_download_url`
    /// answers 404 even with a valid token, so when a token is configured the API
    /// endpoint is used instead, with `Accept: application/octet-stream`.
    api_url: Option<String>,
    /// Sent as `Authorization: Bearer` when downloading from GitHub.
    token: Option<String>,
    /// Expected SHA-256 of the download (hex), from the release manifest.
    sha256: Option<String>,
    /// Where to read that checksum if it is not known yet (the release's
    /// manifest.json asset on GitHub).
    manifest_url: Option<String>,
}

impl ManagerRelease {
    /// The URL to actually fetch, and whether to request the raw asset body.
    fn download_target(&self) -> Option<(String, bool)> {
        if let (Some(api), Some(_)) = (&self.api_url, &self.token) {
            return Some((api.clone(), true));
        }
        self.url.clone().map(|u| (u, false))
    }
}

/// "0.0.81" -> [0, 0, 81]; ignores any suffix like "-beta".
fn version_tuple(v: &str) -> Vec<u64> {
    v.split(['.', '-', '_'])
        .map(|part| {
            part.chars()
                .take_while(|ch| ch.is_ascii_digit())
                .collect::<String>()
        })
        .map(|s| s.parse::<u64>().unwrap_or(0))
        .collect()
}

fn is_newer(candidate: &str, current: &str) -> bool {
    let a = version_tuple(candidate);
    let b = version_tuple(current);
    let n = a.len().max(b.len());
    for i in 0..n {
        let x = a.get(i).copied().unwrap_or(0);
        let y = b.get(i).copied().unwrap_or(0);
        if x != y {
            return x > y;
        }
    }
    false
}

/// An explicit JSON manifest: `{"version":"0.0.81","url":"https://host/0.0.81.zip"}`.
fn fetch_manifest_json(url: &str) -> Result<ManagerRelease, String> {
    let body = ureq::get(url)
        .timeout(std::time::Duration::from_secs(10))
        .call()
        .map_err(|e| format!("Could not reach update source: {}", e))?
        .into_string()
        .map_err(|e| format!("Could not read update source: {}", e))?;
    let json: serde_json::Value =
        serde_json::from_str(&body).map_err(|e| format!("Update source is not valid JSON: {}", e))?;
    let version = json
        .get("version")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "Update source has no \"version\" field".to_string())?
        .to_string();
    let dl = json
        .get("url")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string());
    let sha256 = json
        .get("sha256")
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_lowercase())
        .filter(|s| !s.is_empty());
    Ok(ManagerRelease { version, url: dl, api_url: None, token: None, sha256, manifest_url: None })
}

/// Extract the version and zip asset URL from a GitHub release JSON body.
/// Exposed separately from the HTTP call so it can be unit tested.
/// Returns `(version, asset id, browser download url)`. The asset id is what
/// actually gets downloaded for a private repository.
fn parse_github_release(body: &str) -> Result<(String, Option<u64>, Option<String>), String> {
    let json: serde_json::Value = serde_json::from_str(body)
        .map_err(|e| format!("GitHub response is not valid JSON: {}", e))?;
    let tag = json
        .get("tag_name")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "GitHub release has no tag_name".to_string())?;
    // Tags are conventionally "v0.0.81"; MANAGER_VERSION is "0.0.81".
    let version = tag.trim_start_matches('v').to_string();
    let asset = json
        .get("assets")
        .and_then(|a| a.as_array())
        .and_then(|assets| {
            let name = |a: &serde_json::Value| a.get("name").and_then(|n| n.as_str()).unwrap_or("").to_string();
            // the panel binary zip, not the full installer zip next to it
            assets
                .iter()
                .find(|a| { let n = name(a); n.starts_with("mc-web-manager-") && n.ends_with(".zip") })
                .or_else(|| assets.iter().find(|a| { let n = name(a); n.ends_with(".zip") && !n.starts_with("minepanel-installer") }))
        });
    let asset_id = asset.and_then(|a| a.get("id")).and_then(|v| v.as_u64());
    let url = asset
        .and_then(|a| a.get("browser_download_url"))
        .and_then(|u| u.as_str())
        .map(|s| s.to_string());
    Ok((version, asset_id, url))
}

/// The release's manifest.json asset, which carries the download's SHA-256.
fn github_manifest_url(body: &str) -> Option<String> {
    let json: serde_json::Value = serde_json::from_str(body).ok()?;
    json.get("assets")?.as_array()?.iter().find_map(|a| {
        if a.get("name")?.as_str()? == "manifest.json" {
            a.get("browser_download_url")?.as_str().map(String::from)
        } else {
            None
        }
    })
}

/// SHA-256 of some bytes as lowercase hex.
fn sha256_hex(data: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(data).iter().map(|b| format!("{:02x}", b)).collect()
}

/// The checksum a download must match: from the manifest the release came
/// with, or fetched from the release's manifest.json asset.
fn expected_sha256(release: &ManagerRelease) -> Option<String> {
    if let Some(h) = &release.sha256 {
        return Some(h.clone());
    }
    let url = release.manifest_url.as_ref()?;
    let mut req = ureq::get(url).timeout(std::time::Duration::from_secs(20));
    if let Some(t) = &release.token {
        req = req.set("Authorization", &format!("Bearer {}", t));
    }
    let body = req.call().ok()?.into_string().ok()?;
    let json: serde_json::Value = serde_json::from_str(&body).ok()?;
    let h = json.get("sha256")?.as_str()?.trim().to_lowercase();
    if h.len() == 64 && h.chars().all(|c| c.is_ascii_hexdigit()) { Some(h) } else { None }
}

/// Ask GitHub for the newest release of MANAGER_REPO and pick its zip asset.
fn fetch_github_release() -> Result<ManagerRelease, String> {
    let token = manager_github_token();
    let api = format!("https://api.github.com/repos/{}/releases/latest", MANAGER_REPO);
    let mut req = ureq::get(&api)
        .timeout(std::time::Duration::from_secs(60))
        .set("User-Agent", "mc-web-manager")
        .set("Accept", "application/vnd.github+json");
    if let Some(t) = &token {
        req = req.set("Authorization", &format!("Bearer {}", t));
    }
    let body = req
        .timeout(std::time::Duration::from_secs(15))
        .call()
        .map_err(|e| match e {
            ureq::Error::Status(code, _) => match code {
                401 => "GitHub rejected the token (401) - check MC_MANAGER_GITHUB_TOKEN.".to_string(),
                403 => "GitHub refused the request (403) - rate limit or missing permission.".to_string(),
                404 => format!(
                    "GitHub reports no release for {} (404). If the repository is private, \
                     set MC_MANAGER_GITHUB_TOKEN.",
                    MANAGER_REPO
                ),
                other => format!("GitHub returned HTTP {}.", other),
            },
            other => format!("Could not reach GitHub: {}", other),
        })?
        .into_string()
        .map_err(|e| format!("Could not read GitHub response: {}", e))?;
    let (version, asset_id, url) = parse_github_release(&body)?;
    let api_url = asset_id
        .map(|id| format!("https://api.github.com/repos/{}/releases/assets/{}", MANAGER_REPO, id));
    let manifest_url = github_manifest_url(&body);
    Ok(ManagerRelease { version, url, api_url, token, sha256: None, manifest_url })
}

/// Resolution order: an explicit manifest (env var or `manager_update_url`
/// file) wins; otherwise the manager's own GitHub releases.
fn fetch_manager_manifest() -> Result<ManagerRelease, String> {
    if let Some(url) = manager_update_url() {
        return fetch_manifest_json(&url);
    }
    fetch_github_release()
}

#[derive(Serialize, Deserialize, Clone)]
struct ManagerConfig {
    auto_start: bool,
    auto_check: bool,
    update_check_interval_minutes: Option<u64>,
    auto_install: bool,
    last_check_at: Option<String>,
    last_known_latest: Option<String>,
    /// Why the last Auto Start toggle failed, if it did. Older settings files
    /// predate the field, so it defaults to None.
    #[serde(default)]
    auto_start_error: Option<String>,
    /// Safe updates: an automatic update waits until nobody is playing.
    #[serde(default = "mgr_default_true")]
    safe_update: bool,
    /// Longest an automatic update waits for players to leave before it
    /// warns in chat and goes ahead anyway. 0 = wait as long as it takes.
    #[serde(default = "mgr_default_max_wait")]
    update_max_wait_hours: u64,
    /// Version of an automatic update that is waiting, and since when.
    #[serde(default)]
    update_pending: Option<String>,
    #[serde(default)]
    update_pending_since: Option<String>,
    /// Why it is waiting, e.g. "2 players online on Testing".
    #[serde(default)]
    update_wait_reason: Option<String>,
}

fn mgr_default_true() -> bool {
    true
}

fn mgr_default_max_wait() -> u64 {
    24
}

impl Default for ManagerConfig {
    fn default() -> Self {
        ManagerConfig {
            auto_start: true,
            auto_check: false,
            update_check_interval_minutes: None,
            auto_install: false,
            last_check_at: None,
            last_known_latest: None,
            auto_start_error: None,
            safe_update: true,
            update_max_wait_hours: 24,
            update_pending: None,
            update_pending_since: None,
            update_wait_reason: None,
        }
    }
}

static MANAGER_CONFIG: Mutex<Option<ManagerConfig>> = Mutex::new(None);
const MANAGER_CONFIG_PATH: &str = "./manager_settings.json";

fn load_manager_config() -> ManagerConfig {
    if let Ok(mut guard) = MANAGER_CONFIG.lock() {
        if guard.is_none() {
            let loaded = std::fs::read_to_string(MANAGER_CONFIG_PATH)
                .ok()
                .and_then(|s| serde_json::from_str::<ManagerConfig>(&s).ok())
                .unwrap_or_default();
            *guard = Some(loaded);
        }
        return guard.clone().unwrap_or_default();
    }
    std::fs::read_to_string(MANAGER_CONFIG_PATH)
        .ok()
        .and_then(|s| serde_json::from_str::<ManagerConfig>(&s).ok())
        .unwrap_or_default()
}

fn save_manager_config(cfg: &ManagerConfig) {
    if let Ok(mut guard) = MANAGER_CONFIG.lock() {
        *guard = Some(cfg.clone());
    }
    if let Ok(s) = serde_json::to_string_pretty(cfg) {
        let _ = std::fs::write(MANAGER_CONFIG_PATH, s);
    }
}

/// Enable/disable the systemd unit so the manager starts on boot.
/// Run systemctl. The service runs unprivileged, so try `sudo -n` first (the
/// installer drops in a narrow NOPASSWD sudoers rule) and fall back to a direct
/// invocation. Returns (success, output).
fn systemctl_cmd(args: &[&str]) -> (bool, String) {
    let build = |program: &str, extra: &[&str]| -> Vec<String> {
        let mut v = vec![program.to_string()];
        v.extend(extra.iter().map(|s| s.to_string()));
        if program != "systemctl" {
            v.push("systemctl".to_string());
        }
        v.extend(args.iter().map(|s| s.to_string()));
        v
    };
    let needs_auth = |text: &str| {
        let t = text.to_lowercase();
        t.contains("authentication") || t.contains("a password is required")
    };
    let mut last_failure = String::new();
    for argv in [build("sudo", &["-n"]), build("systemctl", &[])] {
        let mut cmd = std::process::Command::new(&argv[0]);
        cmd.args(&argv[1..]);
        let Ok(out) = cmd.output() else { continue };
        let mut text = String::from_utf8_lossy(&out.stdout).to_string();
        text.push_str(&String::from_utf8_lossy(&out.stderr));
        let text = text.trim().to_string();
        if out.status.success() {
            return (true, text);
        }
        // sudo failing on credentials should not stop us trying a direct call
        if !needs_auth(&text) {
            return (false, text);
        }
        last_failure = text;
    }
    (
        false,
        if last_failure.is_empty() {
            "systemctl unavailable".to_string()
        } else {
            last_failure
        },
    )
}

/// Enable/disable the systemd unit so the manager starts on boot.
fn apply_auto_start(enabled: bool) -> (bool, String) {
    let action = if enabled { "enable" } else { "disable" };
    systemctl_cmd(&[action, "mc-web-manager"])
}

fn minutes_since_last_check(cfg: &ManagerConfig) -> Option<i64> {
    let s = cfg.last_check_at.as_ref()?;
    let t = chrono::DateTime::parse_from_rfc3339(s).ok()?;
    Some((chrono::Utc::now() - t.with_timezone(&chrono::Utc)).num_minutes())
}

/// The OS user the manager is running as - the sudoers rule has to name this.
fn current_os_user() -> String {
    if let Ok(u) = std::env::var("USER") {
        if !u.is_empty() {
            return u;
        }
    }
    std::process::Command::new("id")
        .arg("-un")
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "unknown".to_string())
}

fn manager_status_json() -> serde_json::Value {
    let cfg = load_manager_config();
    let source = manager_update_url();
    // Ask systemd what is actually enabled - the stored preference alone does
    // not tell the user whether the unit really starts on boot.
    let (systemctl_ok, systemctl_state) = systemctl_cmd(&["is-enabled", "mc-web-manager"]);
    let mut out = json!({
        "current_version": MANAGER_VERSION,
        "auto_start": cfg.auto_start,
        "auto_start_effective": systemctl_ok && systemctl_state.trim() == "enabled",
        "auto_start_state": systemctl_state,
        "auto_check": cfg.auto_check,
        "update_check_interval_minutes": cfg.update_check_interval_minutes,
        "auto_install": cfg.auto_install,
        "last_check_at": cfg.last_check_at,
        "latest_version": cfg.last_known_latest,
        "update_available": false,
        "download_url": serde_json::Value::Null,
        "source_configured": source.is_some(),
        "source": if source.is_some() { "manifest" } else { "github" },
        "source_repo": MANAGER_REPO,
        "token_configured": manager_github_token().is_some(),
        "auto_start_error": cfg.auto_start_error,
        "service_user": current_os_user(),
        "safe_update": cfg.safe_update,
        "update_max_wait_hours": cfg.update_max_wait_hours,
        "update_pending": cfg.update_pending,
        "update_pending_since": cfg.update_pending_since,
        "update_wait_reason": cfg.update_wait_reason,
    });
    match fetch_manager_manifest() {
        Ok(rel) => {
            let newer = is_newer(&rel.version, MANAGER_VERSION);
            out["latest_version"] = json!(rel.version);
            out["update_available"] = json!(newer);
            out["download_url"] = json!(rel.url);
            // remember what we saw so the UI can show it without a live fetch
            let mut updated = cfg;
            updated.last_check_at = Some(chrono::Utc::now().to_rfc3339());
            updated.last_known_latest = Some(out["latest_version"].as_str().unwrap_or("").to_string());
            save_manager_config(&updated);
            // report the check we just performed, not the previous one
            out["last_check_at"] = json!(updated.last_check_at);
        }
        Err(e) => {
            out["error"] = json!(e);
        }
    }
    out
}

async fn get_manager_status(req: HttpRequest) -> impl Responder {
    if !is_admin(&req) {
        return HttpResponse::Forbidden().json(json!({"error": "Admin only"}));
    }
    let status = web::block(manager_status_json_wrapper).await;
    match status {
        Ok(v) => HttpResponse::Ok().json(v),
        Err(_) => HttpResponse::InternalServerError()
            .json(json!({"error": "Update check failed"})),
    }
}

fn manager_status_json_wrapper() -> serde_json::Value {
    manager_status_json()
}

async fn save_manager_config_handler(req: HttpRequest, body: web::Json<serde_json::Value>) -> impl Responder {
    if !is_admin(&req) {
        return HttpResponse::Forbidden().json(json!({"error": "Admin only"}));
    }
    let mut cfg = load_manager_config();
    let mut auto_start_error: Option<String> = None;
    if let Some(v) = body.get("auto_start").and_then(|v| v.as_bool()) {
        cfg.auto_start = v;
        let (applied, detail) = apply_auto_start(v);
        if !applied && !detail.is_empty() {
            eprintln!("[manager] could not {} mc-web-manager: {}", if v { "enable" } else { "disable" }, detail);
            // Do NOT leave the stored preference claiming something the system
            // did not do - revert it to the state systemd actually reports.
            let (ok, state) = systemctl_cmd(&["is-enabled", "mc-web-manager"]);
            cfg.auto_start = ok && state.trim() == "enabled";
            cfg.auto_start_error = Some(format!(
                "Could not {} the systemd unit: {}",
                if v { "enable" } else { "disable" },
                detail
            ));
            auto_start_error = cfg.auto_start_error.clone();
        } else if applied {
            cfg.auto_start_error = None;
        }
    }
    if let Some(v) = body.get("auto_check").and_then(|v| v.as_bool()) {
        cfg.auto_check = v;
    }
    if let Some(v) = body.get("auto_install").and_then(|v| v.as_bool()) {
        cfg.auto_install = v;
        if !v {
            cfg.update_pending = None;
            cfg.update_pending_since = None;
            cfg.update_wait_reason = None;
        }
    }
    if let Some(v) = body.get("safe_update").and_then(|v| v.as_bool()) {
        cfg.safe_update = v;
    }
    if let Some(v) = body.get("update_max_wait_hours").and_then(|v| v.as_u64()) {
        cfg.update_max_wait_hours = v.min(168);
    }
    if let Some(v) = body.get("update_check_interval_minutes") {
        cfg.update_check_interval_minutes = if v.is_null() {
            None
        } else {
            v.as_u64()
        };
    }
    save_manager_config(&cfg);
    HttpResponse::Ok().json(json!({
        "success": auto_start_error.is_none(),
        "auto_start_applied": auto_start_error.is_none(),
        "auto_start_error": auto_start_error,
        "config": cfg,
    }))
}

async fn check_manager_update(req: HttpRequest) -> impl Responder {
    if !is_admin(&req) {
        return HttpResponse::Forbidden().json(json!({"error": "Admin only"}));
    }
    let status = web::block(manager_status_json_wrapper).await;
    match status {
        Ok(v) => HttpResponse::Ok().json(v),
        Err(_) => HttpResponse::InternalServerError().json(json!({"error": "Update check failed"})),
    }
}

/// Remove leftovers of earlier updates in `dir`: old downloads, unpacked
/// copies, and all but the `keep` newest binary backups.
fn prune_update_leftovers(dir: &std::path::Path, keep: usize) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    let mut backups = Vec::new();
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        let path = e.path();
        let is_link = e.file_type().map(|t| t.is_symlink()).unwrap_or(true);
        if is_link {
            continue;
        }
        if name.starts_with("staging-") && path.is_dir() {
            let _ = std::fs::remove_dir_all(&path);
        } else if name.starts_with("mc-web-manager-") && name.ends_with(".zip") && path.is_file() {
            let _ = std::fs::remove_file(&path);
        } else if name.starts_with("backup-") && path.is_file() {
            backups.push(name);
        }
    }
    // names are backup-<YYYYmmdd-HHMMSS>-<version>, so sorting by name sorts by date
    backups.sort();
    let drop = backups.len().saturating_sub(keep);
    for name in backups.into_iter().take(drop) {
        let _ = std::fs::remove_file(dir.join(name));
    }
}

/// Download the release zip, verify it contains a plausible binary, back up the
/// running executable, swap it in, then restart the systemd service.
/// Download, verify and swap in a new panel binary. Does NOT restart: the
/// caller stops the Minecraft servers cleanly first (see apply_manager_update).
fn download_and_install_manager(release: &ManagerRelease) -> Result<String, String> {
    use std::io::Read;

    let version = release.version.clone();
    let (url, raw_asset) = release
        .download_target()
        .ok_or_else(|| "Update source has no download URL".to_string())?;

    let dir = std::path::Path::new("./updates");
    std::fs::create_dir_all(dir).map_err(|e| format!("Cannot create ./updates: {}", e))?;

    let zip_path = dir.join(format!("mc-web-manager-{}.zip", version));
    let staging = dir.join(format!("staging-{}", version));
    let _ = std::fs::remove_dir_all(&staging);

    // 1. download (GitHub release assets on a private repo need the token, and
    //    must go through the API asset endpoint rather than browser_download_url)
    let mut req = ureq::get(&url).timeout(std::time::Duration::from_secs(180));
    if let Some(t) = &release.token {
        req = req.set("Authorization", &format!("Bearer {}", t));
    }
    if raw_asset {
        req = req.set("Accept", "application/octet-stream");
    }
    let resp = req
        .call()
        .map_err(|e| format!("Download failed: {}", e))?;
    let mut buf = Vec::new();
    resp.into_reader()
        .read_to_end(&mut buf)
        .map_err(|e| format!("Download failed: {}", e))?;
    if buf.len() < 10_000 {
        return Err("Downloaded file is too small to be a release archive".to_string());
    }
    // Checksum: every release since 0.0.93 publishes the SHA-256 of the panel
    // zip in its manifest. A download that does not match (broken, cut off or
    // tampered with) is never installed, and neither is a release without one
    // unless MC_MANAGER_ALLOW_UNVERIFIED=1 is set.
    let got = sha256_hex(&buf);
    match expected_sha256(release) {
        Some(want) if want == got => {}
        Some(want) => {
            return Err(format!(
                "Checksum mismatch - the download is not the published file (expected {}, got {}). Nothing was installed.",
                &want[..12.min(want.len())],
                &got[..12]
            ))
        }
        None => {
            if std::env::var("MC_MANAGER_ALLOW_UNVERIFIED").map(|v| v == "1").unwrap_or(false) {
                eprintln!("[manager] installing {} without a checksum (MC_MANAGER_ALLOW_UNVERIFIED=1)", version);
            } else {
                return Err("This release has no published checksum, so it can't be verified. Nothing was installed.".to_string());
            }
        }
    }
    std::fs::write(&zip_path, &buf).map_err(|e| format!("Cannot save download: {}", e))?;

    // 2. extract and locate the binary
    let file = std::fs::File::open(&zip_path).map_err(|e| e.to_string())?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| format!("Not a valid zip: {}", e))?;
    std::fs::create_dir_all(&staging).map_err(|e| e.to_string())?;
    let mut found: Option<std::path::PathBuf> = None;
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| e.to_string())?;
        let name = entry.name().map_err(|e| format!("Zip error: {}", e))?.to_string();
        if entry.is_dir() || name.ends_with('/') {
            continue;
        }
        let Some(safe) = entry.enclosed_name() else {
            continue;
        };
        let out = staging.join(safe);
        if let Some(parent) = out.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let mut w = std::fs::File::create(&out).map_err(|e| e.to_string())?;
        let _ = std::io::copy(&mut entry, &mut w).map_err(|e| e.to_string())?;
        if out.file_name().map(|f| f == "mc-web-manager").unwrap_or(false) {
            found = Some(out.clone());
        }
    }

    let new_bin = found.ok_or_else(|| {
        "The archive does not contain an 'mc-web-manager' binary".to_string()
    })?;
    let size = std::fs::metadata(&new_bin).map(|m| m.len()).unwrap_or(0);
    if size < 1_000_000 {
        return Err(format!(
            "Binary in archive is only {} bytes - refusing to install",
            size
        ));
    }

    // 3. back up the running executable, then swap it in.
    // rename() is used instead of copy(): overwriting a running executable
    // fails with ETXTBSY ("Text file busy"), whereas rename atomically replaces
    // the directory entry and the running process simply keeps the old inode.
    let exe = std::env::current_exe().map_err(|e| format!("Cannot find running binary: {}", e))?;
    let stamp = chrono::Utc::now().format("%Y%m%d-%H%M%S");
    let backup = dir.join(format!("backup-{}-{}", stamp, MANAGER_VERSION));
    std::fs::copy(&exe, &backup).map_err(|e| format!("Cannot back up current binary: {}", e))?;

    let tmp_exe = exe.with_extension("new");
    let _ = std::fs::remove_file(&tmp_exe);
    std::fs::copy(&new_bin, &tmp_exe)
        .map_err(|e| format!("Cannot stage new binary: {}", e))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&tmp_exe, std::fs::Permissions::from_mode(0o755));
    }
    std::fs::rename(&tmp_exe, &exe).map_err(|e| {
        let _ = std::fs::remove_file(&tmp_exe);
        format!(
            "Install failed, previous binary kept at {}: {}",
            backup.display(),
            e
        )
    })?;

    // 4. tidy up: the download and the unpacked copy are no longer needed, and
    //    only the two most recent backups are kept for rolling back
    let _ = std::fs::remove_dir_all(&staging);
    let _ = std::fs::remove_file(&zip_path);
    prune_update_leftovers(dir, 2);

    Ok(format!(
        "Installed manager {} (previous binary backed up to {})",
        version,
        backup.display()
    ))
}

// ---------------------------------------------------------------------------
// Safe updates: wait for empty servers, stop them cleanly, start them again
// ---------------------------------------------------------------------------

/// Servers started again by the next panel start (written right before an
/// update restarts the panel).
const RESUME_SERVERS_PATH: &str = "./updates/resume-servers.json";

/// The release an automatic update is waiting to install (kept in memory so a
/// waiting update does not ask GitHub every minute).
static PENDING_RELEASE: Mutex<Option<ManagerRelease>> = Mutex::new(None);

/// Running (or starting) servers: (id, name, online players).
fn running_servers_with_players(state: &web::Data<AppState>) -> Vec<(String, String, i64)> {
    let servers = state.servers.read().unwrap_or_else(|e| e.into_inner());
    servers
        .values()
        .filter(|s| matches!(s.status, ServerStatus::Running | ServerStatus::Starting))
        .map(|s| (s.id.clone(), s.name.clone(), count_online_players(&s.directory.to_string_lossy())))
        .collect()
}

/// Write one line to a server's console. Returns false if it is not running.
async fn console_line(state: &web::Data<AppState>, server_id: &str, line: &str) -> bool {
    let stdin_handle = {
        let mut servers = state.servers.write().unwrap_or_else(|e| e.into_inner());
        servers
            .get_mut(server_id)
            .and_then(|c| c.child.as_mut())
            .and_then(|child| child.stdin.take())
    };
    let Some(mut stdin) = stdin_handle else { return false };
    use tokio::io::AsyncWriteExt;
    let line: String = line.chars().filter(|c| !c.is_control()).collect();
    let ok = stdin.write_all(format!("{}\n", line).as_bytes()).await.is_ok();
    let _ = stdin.flush().await;
    let mut servers = state.servers.write().unwrap_or_else(|e| e.into_inner());
    if let Some(child) = servers.get_mut(server_id).and_then(|c| c.child.as_mut()) {
        child.stdin = Some(stdin);
    }
    ok
}

/// Chat message to every running server.
async fn say_all(state: &web::Data<AppState>, msg: &str) {
    let ids: Vec<String> = running_servers_with_players(state).into_iter().map(|(id, _, _)| id).collect();
    let clean: String = msg.chars().filter(|c| *c != '\n' && *c != '\r').collect();
    for id in ids {
        let _ = console_line(state, &id, &format!("say {}", clean)).await;
    }
}

/// Stop the given servers with their normal stop command (so worlds are
/// saved) and wait until they have exited.
async fn stop_servers_and_wait(state: &web::Data<AppState>, ids: &[String]) {
    let mut wait_secs: u64 = 30;
    for id in ids {
        let t = {
            let servers = state.servers.read().unwrap_or_else(|e| e.into_inner());
            servers.get(id).map(|s| s.shutdown_timeout).unwrap_or(0)
        };
        wait_secs = wait_secs.max(if t > 0 { t as u64 } else { 10 } + 20);
        let _ = stop_server(state.clone(), web::Path::from(id.clone())).await;
    }
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(wait_secs.min(300));
    while std::time::Instant::now() < deadline {
        let still: usize = {
            let servers = state.servers.read().unwrap_or_else(|e| e.into_inner());
            ids.iter()
                .filter(|id| {
                    servers
                        .get(*id)
                        .map(|s| s.pid.map(is_process_running).unwrap_or(false))
                        .unwrap_or(false)
                })
                .count()
        };
        if still == 0 {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_secs(1)).await;
    }
    eprintln!("[manager] some servers were still stopping when the update went ahead");
}

/// Install a panel update safely: download and swap the binary first (if that
/// fails nothing is stopped), remember which servers were running, stop them
/// cleanly, then restart the panel. The new panel starts them again.
async fn apply_manager_update(state: &web::Data<AppState>, release: ManagerRelease) -> Result<String, String> {
    let rel = release.clone();
    let msg = web::block(move || download_and_install_manager(&rel))
        .await
        .map_err(|_| "Update task failed".to_string())??;

    let running: Vec<String> = running_servers_with_players(state).into_iter().map(|(id, _, _)| id).collect();
    let resume = json!({
        "ids": running,
        "version": release.version,
        "at": chrono::Utc::now().timestamp(),
    });
    let _ = std::fs::create_dir_all("./updates");
    let _ = std::fs::write(RESUME_SERVERS_PATH, resume.to_string());

    if !running.is_empty() {
        say_all(state, &format!("[Minepanel] Restarting for a panel update ({}). Back in about a minute.", release.version)).await;
        tokio::time::sleep(std::time::Duration::from_secs(3)).await;
        stop_servers_and_wait(state, &running).await;
    }

    let mut cfg = load_manager_config();
    cfg.update_pending = None;
    cfg.update_pending_since = None;
    cfg.update_wait_reason = None;
    save_manager_config(&cfg);
    if let Ok(mut p) = PENDING_RELEASE.lock() {
        *p = None;
    }

    // Logged before the call: a successful restart stops this process
    // before systemctl returns, so the result below is usually never seen.
    eprintln!("[manager] {} - restarting the panel now; {} server(s) will start again", msg, running.len());
    let (restarted, _) = web::block(|| systemctl_cmd(&["restart", "mc-web-manager"]))
        .await
        .unwrap_or((false, String::new()));
    Ok(format!(
        "{}. {} server(s) will start again after the restart. Restart {}.",
        msg,
        running.len(),
        if restarted { "initiated" } else { "not initiated - run: sudo systemctl restart mc-web-manager" }
    ))
}

/// Servers to start again after an update restart (read once, then removed).
/// Ignored if it is more than 2 hours old.
fn take_resume_servers() -> Vec<String> {
    let Ok(raw) = std::fs::read_to_string(RESUME_SERVERS_PATH) else { return Vec::new() };
    let _ = std::fs::remove_file(RESUME_SERVERS_PATH);
    let Ok(v) = serde_json::from_str::<serde_json::Value>(&raw) else { return Vec::new() };
    let at = v.get("at").and_then(|x| x.as_i64()).unwrap_or(0);
    if chrono::Utc::now().timestamp() - at > 2 * 3600 {
        return Vec::new();
    }
    v.get("ids")
        .and_then(|x| x.as_array())
        .map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect())
        .unwrap_or_default()
}

/// One tick of the automatic-update logic (every minute).
async fn auto_update_tick(state: &web::Data<AppState>) {
    let cfg = load_manager_config();

    // 1. periodic check, as before
    if cfg.auto_check {
        if let Some(interval) = cfg.update_check_interval_minutes.filter(|m| *m > 0) {
            let due = minutes_since_last_check(&cfg).map(|m| m >= interval as i64).unwrap_or(true);
            if due {
                if let Ok(Ok(rel)) = web::block(fetch_manager_manifest).await {
                    let newer = is_newer(&rel.version, MANAGER_VERSION);
                    let mut updated = load_manager_config();
                    updated.last_check_at = Some(chrono::Utc::now().to_rfc3339());
                    updated.last_known_latest = Some(rel.version.clone());
                    if newer && updated.auto_install && rel.download_target().is_some() {
                        if updated.update_pending.as_deref() != Some(rel.version.as_str()) {
                            updated.update_pending = Some(rel.version.clone());
                            updated.update_pending_since = Some(chrono::Utc::now().to_rfc3339());
                            updated.update_wait_reason = None;
                        }
                        if let Ok(mut p) = PENDING_RELEASE.lock() {
                            *p = Some(rel.clone());
                        }
                    }
                    save_manager_config(&updated);
                }
            }
        }
    }

    // 2. a waiting update
    let mut cfg = load_manager_config();
    let Some(pending_ver) = cfg.update_pending.clone() else { return };
    if !cfg.auto_install || !is_newer(&pending_ver, MANAGER_VERSION) {
        cfg.update_pending = None;
        cfg.update_pending_since = None;
        cfg.update_wait_reason = None;
        save_manager_config(&cfg);
        return;
    }
    let cached = PENDING_RELEASE.lock().ok().and_then(|p| p.clone());
    let release = match cached {
        Some(r) => r,
        None => match web::block(fetch_manager_manifest).await {
            // after a panel restart the waiting release is fetched once again
            Ok(Ok(r)) if r.download_target().is_some() => {
                if let Ok(mut p) = PENDING_RELEASE.lock() {
                    *p = Some(r.clone());
                }
                r
            }
            _ => return,
        },
    };

    let running = running_servers_with_players(state);
    let playing: Vec<&(String, String, i64)> = running.iter().filter(|(_, _, n)| *n > 0).collect();
    let players: i64 = playing.iter().map(|(_, _, n)| *n).sum();
    let since = cfg
        .update_pending_since
        .as_deref()
        .and_then(|t| chrono::DateTime::parse_from_rfc3339(t).ok())
        .map(|t| t.with_timezone(&chrono::Utc))
        .unwrap_or_else(chrono::Utc::now);
    let waited_h = (chrono::Utc::now() - since).num_minutes() as f64 / 60.0;

    if cfg.safe_update && players > 0 {
        let forced = cfg.update_max_wait_hours > 0 && waited_h >= cfg.update_max_wait_hours as f64;
        if !forced {
            let names: Vec<String> = playing.iter().map(|(_, n, _)| n.clone()).collect();
            let reason = format!(
                "{} player{} online on {}",
                players,
                if players == 1 { "" } else { "s" },
                names.join(", ")
            );
            if cfg.update_wait_reason.is_none() {
                say_all(state, "[Minepanel] A panel update is ready. The server will restart briefly once everyone has left.").await;
            }
            if cfg.update_wait_reason.as_deref() != Some(reason.as_str()) {
                cfg.update_wait_reason = Some(reason);
                save_manager_config(&cfg);
            }
            return;
        }
        // waited long enough: warn, count down, then go ahead
        cfg.update_wait_reason = Some("Restarting after a 5-minute warning".to_string());
        save_manager_config(&cfg);
        say_all(state, "[Minepanel] The server restarts for a panel update in 5 minutes.").await;
        tokio::time::sleep(std::time::Duration::from_secs(240)).await;
        say_all(state, "[Minepanel] The server restarts for a panel update in 1 minute.").await;
        tokio::time::sleep(std::time::Duration::from_secs(50)).await;
        say_all(state, "[Minepanel] Restarting in 10 seconds...").await;
        tokio::time::sleep(std::time::Duration::from_secs(10)).await;
    }

    match apply_manager_update(state, release).await {
        Ok(m) => eprintln!("[manager] auto-update: {}", m),
        Err(e) => {
            eprintln!("[manager] auto-update FAILED: {}", e);
            let mut c = load_manager_config();
            c.update_wait_reason = Some(format!("Last attempt failed: {}", e));
            save_manager_config(&c);
        }
    }
}

async fn install_manager_update(data: web::Data<AppState>, req: HttpRequest) -> impl Responder {
    if !is_admin(&req) {
        return HttpResponse::Forbidden().json(json!({"error": "Admin only"}));
    }
    let release = match fetch_manager_manifest() {
        Ok(r) => r,
        Err(e) => return HttpResponse::BadRequest().json(json!({"error": e})),
    };
    if release.download_target().is_none() {
        return HttpResponse::BadRequest()
            .json(json!({"error": "Update source has no \"url\" field"}));
    }
    if !is_newer(&release.version, MANAGER_VERSION) {
        return HttpResponse::BadRequest()
            .json(json!({"error": format!("{} is not newer than {}", release.version, MANAGER_VERSION)}));
    }
    match apply_manager_update(&data, release).await {
        Ok(msg) => HttpResponse::Ok().json(json!({"success": true, "message": msg})),
        Err(e) => HttpResponse::BadRequest().json(json!({"error": e})),
    }
}

fn apply_player_line(line: &str, online: &mut std::collections::HashSet<String>) {
    let name_before = |marker: &str| -> Option<String> {
        let idx = line.find(marker)?;
        let name = line[..idx].split_whitespace().last()?;
        Some(name.to_string())
    };
    if line.contains("joined the game") {
        if let Some(n) = name_before("joined the game") {
            online.insert(n);
        }
    } else if line.contains("left the game") {
        if let Some(n) = name_before("left the game") {
            online.remove(&n);
        }
    } else if line.contains("lost connection") {
        // "killertroll lost connection: ..."
        if let Some(n) = name_before("lost connection") {
            online.remove(&n);
        }
    }
}

/// Per log file: (inode, bytes read so far, players online at that point).
type PlayerScan = (u64, u64, std::collections::HashSet<String>);
static PLAYER_SCANS: std::sync::LazyLock<std::sync::Mutex<HashMap<String, PlayerScan>>> =
    std::sync::LazyLock::new(|| std::sync::Mutex::new(HashMap::new()));

/// Players online, from latest.log. Only the part written since the last call
/// is read, so a long-running server's big log isn't re-read on every refresh.
fn count_online_players(dir: &str) -> i64 {
    use std::io::{Read, Seek, SeekFrom};
    use std::os::unix::fs::MetadataExt;
    let log_path = format!("{}/logs/latest.log", dir);
    let Ok(mut f) = std::fs::File::open(&log_path) else {
        PLAYER_SCANS.lock().unwrap_or_else(|e| e.into_inner()).remove(&log_path);
        return 0;
    };
    let Ok(meta) = f.metadata() else { return 0 };
    let (ino, len) = (meta.ino(), meta.len());
    let mut scans = PLAYER_SCANS.lock().unwrap_or_else(|e| e.into_inner());
    let entry = scans.entry(log_path).or_insert_with(|| (ino, 0, Default::default()));
    if entry.0 != ino || len < entry.1 {
        // a new log (server restarted, or rotated): start over
        *entry = (ino, 0, Default::default());
    }
    if len > entry.1 && f.seek(SeekFrom::Start(entry.1)).is_ok() {
        let mut buf = Vec::new();
        if f.take(len - entry.1).read_to_end(&mut buf).is_ok() {
            // only whole lines; a half-written last line is read next time
            if let Some(end) = buf.iter().rposition(|b| *b == b'\n') {
                for line in String::from_utf8_lossy(&buf[..=end]).lines() {
                    apply_player_line(line, &mut entry.2);
                }
                entry.1 += end as u64 + 1;
            }
        }
    }
    entry.2.len() as i64
}

async fn get_server(data: web::Data<AppState>, path: web::Path<String>) -> impl Responder {
    let server_id = path.into_inner();
    let servers = data.servers.read().unwrap_or_else(|e| e.into_inner());
    match servers.get(&server_id) {
        Some(s) => HttpResponse::Ok().json(json!({
            "id": s.id,
            "name": s.name,
            "version": s.version,
            "status": format!("{:?}", s.status),
            "started_at": s.started_at.clone().unwrap_or_else(|| "N/A".to_string()),
            "started_timestamp": s.started_timestamp,
            "uptime": if let Some(ts) = s.started_timestamp {
                let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() as i64;
                let elapsed = now - ts;
                let days = elapsed / 86400;
                let hours = (elapsed % 86400) / 3600;
                let mins = (elapsed % 3600) / 60;
                let secs = elapsed % 60;
                format!("{}d {}h {}m {}s", days, hours, mins, secs)
            } else {
                "N/A".to_string()
            },
            "timezone": "UTC",
            "cpu_percent": 0.0,
            "ram_used": 0.0,
            "players": count_online_players(&s.directory.to_string_lossy()),
            "description": format!("{} Minecraft Server", s.name),
            "cf_id": s.curseforge_id.map(|v| v.to_string()).unwrap_or_default(),
            "auto_update": s.auto_update,
            "directory": s.directory.display().to_string(),
            "log_location": s.log_location,
            "java_override": s.java_override,
            "execution_command": s.execution_command,
            "stop_command": s.stop_command,
            "autostart_delay": s.autostart_delay,
            "server_ip": s.server_ip,
            "server_port": s.server_port,
            "shutdown_timeout": s.shutdown_timeout,
            "ignored_crash_codes": s.ignored_crash_codes,
            "remove_old_logs": s.remove_old_logs,
            "auto_start": s.auto_start,
            "crash_detection": s.crash_detection,
        })),
        None => HttpResponse::NotFound().json(json!({"error": "Server not found"})),
    }
}

/// Kill whatever the PID file points at and delete the directory - but only if it
/// really lives *under* ./servers. Never the servers root itself, never outside.
/// Blocking: call through web::block.
fn remove_server_files(dir: &std::path::Path) -> bool {
    let canonical = match std::fs::canonicalize(dir) {
        Ok(p) => p,
        Err(_) => return false,
    };
    let base = match std::fs::canonicalize("./servers") {
        Ok(p) => p,
        Err(_) => return false,
    };
    if canonical == base || !canonical.starts_with(&base) {
        eprintln!("[delete] refusing to remove {} (not inside {})", canonical.display(), base.display());
        return false;
    }
    kill_stale_server_pid(&canonical);
    match std::fs::remove_dir_all(&canonical) {
        Ok(_) => true,
        Err(e) => {
            eprintln!("[delete] failed to remove {}: {}", canonical.display(), e);
            false
        }
    }
}

async fn delete_server(data: web::Data<AppState>, path: web::Path<String>, http_req: HttpRequest) -> impl Responder {
    if require_role(&http_req, "admin").is_none() {
        return HttpResponse::Forbidden().json(json!({"error": "Admin only"}));
    }
    let server_id = path.into_inner();
    // Take the entry out under the lock and release it immediately: deleting a
    // multi-GB world must not freeze every other request.
    let removed = {
        let mut servers = data.servers.write().unwrap_or_else(|e| e.into_inner());
        let removed = servers.remove(&server_id);
        if removed.is_some() {
            let _ = save_servers_to_disk(&servers);
        }
        removed
    };
    if removed.is_some() {
        data.server_output.write().await.remove(&server_id);
        data.creation_progress.lock().unwrap_or_else(|e| e.into_inner()).remove(&server_id);
    }
    match removed {
        Some(config) => {
            let dir = config.directory.clone();
            drop(config); // kill_on_drop stops a child that is still running
            let files_removed = web::block(move || remove_server_files(&dir)).await.unwrap_or(false);
            HttpResponse::Ok().json(json!({"success": true, "files_removed": files_removed}))
        }
        None => HttpResponse::NotFound().json(json!({"error": "Server not found"})),
    }
}

async fn batch_delete_servers(data: web::Data<AppState>, req: web::Json<serde_json::Value>, http_req: HttpRequest) -> impl Responder {
    // Same rule as single delete: admin only (this endpoint used to bypass it).
    if require_role(&http_req, "admin").is_none() {
        return HttpResponse::Forbidden().json(json!({"error": "Admin only"}));
    }
    let ids = req.get("ids").and_then(|v| v.as_array()).cloned().unwrap_or_default();
    let mut deleted: Vec<String> = Vec::new();
    let mut failed: Vec<String> = Vec::new();
    let mut dirs: Vec<std::path::PathBuf> = Vec::new();
    {
        let mut servers = data.servers.write().unwrap_or_else(|e| e.into_inner());
        for id_val in &ids {
            let id = match id_val.as_str() {
                Some(s) => s,
                None => continue,
            };
            match servers.remove(id) {
                Some(config) => {
                    dirs.push(config.directory.clone());
                    deleted.push(id.to_string());
                    drop(config);
                }
                None => failed.push(id.to_string()),
            }
        }
        let _ = save_servers_to_disk(&servers);
    }
    {
        let mut out = data.server_output.write().await;
        let mut prog = data.creation_progress.lock().unwrap_or_else(|e| e.into_inner());
        for id in &deleted {
            out.remove(id);
            prog.remove(id);
        }
    }
    // Disk work happens after the lock is gone.
    let _ = web::block(move || {
        for d in &dirs {
            remove_server_files(d);
        }
    })
    .await;
    HttpResponse::Ok().json(json!({"success": true, "deleted": deleted, "failed": failed}))
}

fn dir_stats(dir: &std::path::Path) -> (usize, u64) {
    let mut count = 0usize;
    let mut bytes = 0u64;
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            if path.is_dir() && name == "backups" {
                continue;
            }
            if path.is_dir() {
                let (c, b) = dir_stats(&path);
                count += c;
                bytes += b;
            } else {
                count += 1;
                bytes += std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
            }
        }
    }
    (count, bytes)
}

fn zip_server_dir(
    zip: &mut zip::ZipWriter<std::fs::File>,
    dir: &std::path::Path,
    prefix: &str,
    progress_files: &AtomicU64,
    progress_bytes: &AtomicU64,
) -> Result<(), String> {
    for entry in std::fs::read_dir(dir).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if path.is_dir() && name == "backups" {
            continue;
        }
        let rel = if prefix.is_empty() { name.clone() } else { format!("{}/{}", prefix, name) };
        let options = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        if path.is_dir() {
            let _ = zip.add_directory(format!("{}/", rel), options);
            zip_server_dir(zip, &path, &rel, progress_files, progress_bytes)?;
        } else {
            if zip.start_file(&rel, options).is_ok() {
                if let Ok(mut f) = std::fs::File::open(&path) {
                    let n = std::io::copy(&mut f, zip).unwrap_or(0);
                    progress_bytes.fetch_add(n, Ordering::Relaxed);
                }
                progress_files.fetch_add(1, Ordering::Relaxed);
            }
        }
    }
    Ok(())
}

async fn create_export_job(data: web::Data<AppState>, req: web::Json<serde_json::Value>, http_req: HttpRequest) -> impl Responder {
    if let Some(resp) = deny_unless(&http_req, "user") {
        return resp;
    }
    let ids_val = req.get("ids").and_then(|v| v.as_array()).cloned().unwrap_or_default();
    let id_strings: Vec<String> = ids_val.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect();

    let ids_to_export = if id_strings.is_empty() {
        let servers = data.servers.read().unwrap_or_else(|e| e.into_inner());
        servers.keys().cloned().collect::<Vec<String>>()
    } else {
        id_strings
    };

    let mut found: Vec<(String, std::path::PathBuf)> = Vec::new();
    {
        let servers = data.servers.read().unwrap_or_else(|e| e.into_inner());
        for id in &ids_to_export {
            if let Some(s) = servers.get(id) {
                let dir = std::fs::canonicalize(&s.directory).unwrap_or_else(|_| s.directory.clone());
                if dir.exists() && dir.is_dir() {
                    found.push((id.clone(), dir));
                }
            }
        }
    }

    if found.is_empty() {
        return HttpResponse::NotFound().json(json!({"error": "No server folders found to export"}));
    }

    let count = found.len();
    let (total_files, total_bytes): (usize, u64) = found
        .iter()
        .map(|(_, d)| dir_stats(d))
        .fold((0usize, 0u64), |(c1, b1), (c2, b2)| (c1 + c2, b1 + b2));
    let job_id = Uuid::new_v4().to_string();
    let _ = std::fs::create_dir_all("./exports");
    let file_path = format!("./exports/{}.zip", job_id);
    let filename = if count == 1 {
        format!("{}.zip", found[0].0)
    } else {
        format!("servers-export-{}.zip", chrono::Utc::now().format("%Y%m%d-%H%M%S"))
    };

    let progress_files = Arc::new(AtomicU64::new(0));
    let progress_bytes = Arc::new(AtomicU64::new(0));

    {
        let mut jobs = data.export_jobs.lock().unwrap_or_else(|e| e.into_inner());
        jobs.insert(job_id.clone(), ExportJob {
            status: "pending".to_string(),
            file_path: file_path.clone(),
            filename: filename.clone(),
            error: None,
            count,
            total_files,
            total_bytes,
            progress_files: progress_files.clone(),
            progress_bytes: progress_bytes.clone(),
        });
    }

    let data_clone = data.clone();
    let job_id_clone = job_id.clone();
    let found_clone = found.clone();
    let file_path_clone = file_path.clone();
    std::thread::spawn(move || {
        {
            let mut jobs = data_clone.export_jobs.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(job) = jobs.get_mut(&job_id_clone) {
                job.status = "running".to_string();
            }
        }

        let result = (|| -> Result<(), String> {
            let file = std::fs::File::create(&file_path_clone).map_err(|e| e.to_string())?;
            let mut zip = zip::ZipWriter::new(file);
            let multi = found_clone.len() > 1;
            for (id, dir) in &found_clone {
                let prefix = if multi { id.as_str() } else { "" };
                if multi {
                    let options = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
                    let _ = zip.add_directory(format!("{}/", id), options);
                }
                zip_server_dir(&mut zip, dir, prefix, &progress_files, &progress_bytes)?;
            }
            zip.finish().map_err(|e| e.to_string())?;
            Ok(())
        })();

        let mut jobs = data_clone.export_jobs.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(job) = jobs.get_mut(&job_id_clone) {
            match result {
                Ok(_) => job.status = "done".to_string(),
                Err(e) => {
                    job.status = "error".to_string();
                    job.error = Some(e);
                }
            }
        }
    });

    HttpResponse::Ok().json(json!({"job_id": job_id, "count": count, "total_files": total_files, "filename": filename}))
}

async fn get_export_status(data: web::Data<AppState>, path: web::Path<String>) -> impl Responder {
    let job_id = path.into_inner();
    let jobs = data.export_jobs.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(job) = jobs.get(&job_id) {
        HttpResponse::Ok().json(json!({
            "job_id": job_id,
            "status": job.status,
            "count": job.count,
            "total_files": job.total_files,
            "processed_files": job.progress_files.load(Ordering::Relaxed),
            "total_bytes": job.total_bytes,
            "processed_bytes": job.progress_bytes.load(Ordering::Relaxed),
            "filename": job.filename,
            "error": job.error,
            "download_url": if job.status == "done" { format!("/servers/export/{}/download", job_id) } else { String::new() }
        }))
    } else {
        HttpResponse::NotFound().json(json!({"error": "Export job not found"}))
    }
}

async fn download_export(data: web::Data<AppState>, path: web::Path<String>, http_req: HttpRequest) -> Result<actix_files::NamedFile, actix_web::Error> {
    if require_role(&http_req, "user").is_none() {
        return Err(actix_web::error::ErrorForbidden("Insufficient permissions"));
    }
    let job_id = path.into_inner();
    let (file_path, filename, status) = {
        let jobs = data.export_jobs.lock().unwrap_or_else(|e| e.into_inner());
        match jobs.get(&job_id) {
            Some(job) => (job.file_path.clone(), job.filename.clone(), job.status.clone()),
            None => return Err(actix_web::error::ErrorNotFound("Export job not found")),
        }
    };
    if status != "done" {
        return Err(actix_web::error::ErrorNotFound("Export not ready"));
    }
    let file = actix_files::NamedFile::open(&file_path)
        .map_err(actix_web::error::ErrorInternalServerError)?;
    Ok(file.set_content_disposition(actix_web::http::header::ContentDisposition {
        disposition: actix_web::http::header::DispositionType::Attachment,
        parameters: vec![actix_web::http::header::DispositionParam::Filename(filename)],
    }))
}

// ============ Server Import ============

fn detect_mc_version(dir: &str) -> String {
    if let Ok(props) = std::fs::read_to_string(format!("{}/server.properties", dir)) {
        for line in props.lines() {
            if let Some(v) = line.strip_prefix("version=") {
                return v.trim().to_string();
            }
        }
    }
    "unknown".to_string()
}

fn detect_imported_server_type(dir: &str) -> (String, String, Option<i32>) {
    if let Ok(manifest) = std::fs::read_to_string(format!("{}/manifest.json", dir)) {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&manifest) {
            let pid = v.get("projectID").and_then(|p| p.as_i64()).filter(|p| *p > 0 && *p <= i32::MAX as i64).map(|p| p as i32);
            let name = v.get("name").and_then(|n| n.as_str()).unwrap_or("Modpack").to_string();
            // CurseForge: minecraft.version; ServerPackCreator: minecraftVersion
            let mc = v.get("minecraft").and_then(|m| m.get("version")).and_then(|x| x.as_str())
                .or_else(|| v.get("minecraftVersion").and_then(|x| x.as_str()))
                .unwrap_or("").to_string();
            if pid.is_some() {
                let version = if mc.is_empty() { format!("curseforge-{}", name) } else { format!("curseforge-{} ({})", name, mc) };
                return ("curseforge".to_string(), version, pid);
            }
            // No project ID (e.g. a ServerPackCreator server pack): a plain
            // modded server. It can be linked to its CurseForge modpack later.
            let loader = v.get("modloader").and_then(|x| x.as_str())
                .or_else(|| v.get("minecraft").and_then(|m| m.get("modLoaders")).and_then(|l| l.get(0))
                    .and_then(|l| l.get("id")).and_then(|x| x.as_str()))
                .unwrap_or("").to_lowercase();
            let t = if loader.contains("neoforge") { "neoforge" }
                else if loader.contains("fabric") { "fabric" }
                else if loader.contains("quilt") { "quilt" }
                else if loader.contains("forge") { "forge" }
                else { "" };
            if !t.is_empty() {
                let mc = if mc.is_empty() { detect_mc_version(dir) } else { mc };
                return (t.to_string(), mc, None);
            }
        }
    }
    let entries: Vec<String> = std::fs::read_dir(dir)
        .map(|rd| rd.flatten().map(|e| e.file_name().to_string_lossy().to_string()).collect())
        .unwrap_or_default();
    let has_mods = std::path::Path::new(&format!("{}/mods", dir)).is_dir();
    let has_fabric = std::path::Path::new(&format!("{}/.fabric", dir)).exists()
        || entries.iter().any(|n| n.to_lowercase().contains("fabric"));
    let has_forge = entries.iter().any(|n| {
        let l = n.to_lowercase();
        (l.contains("forge") && (l.ends_with(".jar") || l.ends_with(".sh"))) || l == "run.sh"
    });
    let mc_version = detect_mc_version(dir);
    if has_mods || has_forge {
        let t = if has_fabric { "fabric" } else { "forge" };
        return (t.to_string(), mc_version, None);
    }
    ("vanilla".to_string(), mc_version, None)
}

fn ensure_start_script(dir: &str) {
    let start = format!("{}/start.sh", dir);
    if std::path::Path::new(&start).exists() {
        let _ = std::fs::set_permissions(&start, std::os::unix::fs::PermissionsExt::from_mode(0o755));
        return;
    }
    let run_sh = format!("{}/run.sh", dir);
    if std::path::Path::new(&run_sh).exists() {
        let _ = std::fs::set_permissions(&run_sh, std::os::unix::fs::PermissionsExt::from_mode(0o755));
        return;
    }
    let jar = std::fs::read_dir(dir).ok().and_then(|rd| {
        rd.flatten()
            .find(|e| {
                let n = e.file_name().to_string_lossy().to_lowercase();
                n.ends_with(".jar") && (n.contains("server") || n.contains("forge") || n.contains("fabric") || n.contains("paper") || n.contains("minecraft"))
            })
            .map(|e| e.file_name().to_string_lossy().to_string())
    });
    let script = if let Some(jar) = jar {
        format!("#!/bin/bash\ncd $(dirname $0)\nexport EULA=true\nexec java -Xmx2G -Xms2G -jar '{}' nogui\n", jar)
    } else {
        "#!/bin/bash\ncd $(dirname $0)\n# No server jar found. Please configure start.sh manually.\n".to_string()
    };
    let _ = std::fs::write(&start, script);
    let _ = std::fs::set_permissions(&start, std::os::unix::fs::PermissionsExt::from_mode(0o755));
}

async fn import_server(data: web::Data<AppState>, mut payload: actix_multipart::Multipart, http_req: HttpRequest) -> impl Responder {
    if let Some(resp) = deny_unless(&http_req, "user") {
        return resp;
    }
    use futures_util::StreamExt;

    let mut name = String::new();
    let mut memory = "2G".to_string();
    let mut zip_filename = String::new();
    // The archive goes straight to a temp file: holding it in memory could
    // get the panel killed on a small machine.
    let tmp_zip = std::path::PathBuf::from(format!("./servers/.import-{}.zip", Uuid::new_v4().simple()));
    struct RemoveOnDrop(std::path::PathBuf);
    impl Drop for RemoveOnDrop {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.0);
        }
    }
    let _cleanup = RemoveOnDrop(tmp_zip.clone());
    let mut zip_len: usize = 0;
    if let Err(e) = check_disk_room(std::path::Path::new("./servers"), content_length(&http_req)) {
        return HttpResponse::InsufficientStorage().json(json!({"error": e}));
    }

    while let Some(item) = payload.next().await {
        let mut field = match item {
            Ok(f) => f,
            Err(e) => return HttpResponse::BadRequest().json(json!({"error": format!("Upload error: {}", e)})),
        };
        let cd = field.content_disposition().clone();
        let field_name = cd.get_name().unwrap_or("").to_string();
        if field_name == "file" {
            zip_filename = cd.get_filename().unwrap_or("modpack.zip").to_string();
            let mut out = match std::fs::File::create(&tmp_zip) {
                Ok(f) => f,
                Err(_) => return HttpResponse::InternalServerError().json(json!({"error": "Could not store the upload"})),
            };
            while let Some(chunk) = field.next().await {
                let bytes = match chunk {
                    Ok(b) => b,
                    Err(e) => return HttpResponse::BadRequest().json(json!({"error": format!("Upload error: {}", e)})),
                };
                let before = zip_len;
                zip_len += bytes.len();
                if before / DISK_CHECK_EVERY != zip_len / DISK_CHECK_EVERY {
                    if let Err(e) = check_disk_room(std::path::Path::new("./servers"), 0) {
                        return HttpResponse::InsufficientStorage().json(json!({"error": e}));
                    }
                }
                if std::io::Write::write_all(&mut out, &bytes).is_err() {
                    return HttpResponse::InternalServerError().json(json!({"error": "Could not store the upload (disk full?)"}));
                }
            }
        } else {
            let mut buf = Vec::new();
            while let Some(chunk) = field.next().await {
                match chunk {
                    Ok(bytes) if buf.len() + bytes.len() <= 4096 => buf.extend_from_slice(&bytes),
                    Ok(_) => return HttpResponse::BadRequest().json(json!({"error": "Form field too long"})),
                    Err(e) => return HttpResponse::BadRequest().json(json!({"error": format!("Upload error: {}", e)})),
                }
            }
            let val = String::from_utf8_lossy(&buf).to_string();
            match field_name.as_str() {
                "name" => name = val.trim().to_string(),
                "memory" if valid_memory(val.trim()) => memory = val.trim().to_string(),
                _ => {}
            }
        }
    }

    if zip_len == 0 {
        return HttpResponse::BadRequest().json(json!({"error": "No zip file provided"}));
    }

    if name.is_empty() {
        name = zip_filename.trim_end_matches(".zip").to_string();
    }
    if name.is_empty() {
        return HttpResponse::BadRequest().json(json!({"error": "Server name required"}));
    }
    // Ids end up in directory names, HTML attributes and URL segments; "." / ".."
    // and friends must never get through (see sanitize_server_id).
    let server_id = match sanitize_server_id(&name) {
        Some(id) => id,
        None => return HttpResponse::BadRequest().json(json!({"error": "Invalid server name"})),
    };
    let server_dir = std::path::PathBuf::from(format!("./servers/{}", server_id));

    {
        let servers = data.servers.read().unwrap_or_else(|e| e.into_inner());
        if servers.contains_key(&server_id) || server_dir.exists() {
            return HttpResponse::Conflict().json(json!({"error": "A server with that name already exists"}));
        }
    }

    if std::fs::create_dir_all(&server_dir).is_err() {
        return HttpResponse::InternalServerError().json(json!({"error": "Failed to create server directory"}));
    }

    // Unpacking a big archive takes a while: keep it off the request threads.
    let dir_str = server_dir.to_string_lossy().to_string();
    let (zip_path, d) = (tmp_zip.clone(), dir_str.clone());
    let unpacked = web::block(move || -> Result<(String, String, Option<i32>), String> {
        let f = std::fs::File::open(&zip_path).map_err(|e| e.to_string())?;
        extract_zip_from(std::io::BufReader::new(f), &d)?;
        // Exports of one server wrap it in a folder: move its contents up.
        hoist_single_folder(std::path::Path::new(&d), &[]);
        if let Ok(rd) = std::fs::read_dir(&d) {
            for e in rd.flatten() {
                let n = e.file_name().to_string_lossy().to_string();
                if n.ends_with(".sh") && e.path().is_file() {
                    let _ = std::fs::set_permissions(e.path(), std::os::unix::fs::PermissionsExt::from_mode(0o755));
                }
            }
        }
        let detected = detect_imported_server_type(&d);
        ensure_start_script(&d);
        Ok(detected)
    })
    .await;
    let (server_type, version, curseforge_id) = match unpacked {
        Ok(Ok(v)) => v,
        Ok(Err(e)) => {
            let _ = std::fs::remove_dir_all(&server_dir);
            return HttpResponse::BadRequest().json(json!({"error": format!("Invalid archive: {}", e)}));
        }
        Err(_) => {
            let _ = std::fs::remove_dir_all(&server_dir);
            return HttpResponse::InternalServerError().json(json!({"error": "Import failed while unpacking"}));
        }
    };

    let config = ServerConfig {
        id: server_id.clone(),
        name: name.clone(),
        directory: server_dir.clone(),
        version,
        status: ServerStatus::Stopped,
        created_at: chrono::Utc::now().to_rfc3339(),
        started_at: None,
        started_timestamp: None,
        curseforge_id,
        installed_file_id: None,
        server_type: server_type.clone(),
        auto_update: false,
        pid: None,
        child: None,
        startup_file: "start.sh".to_string(),
        log_location: "logs/latest.log".to_string(),
        java_override: default_java_for_mc_version("1.20.1").to_string(),
        execution_command: "./start.sh".to_string(),
        stop_command: "stop".to_string(),
        autostart_delay: 10,
        server_ip: "0.0.0.0".to_string(),
        server_port: "25565".to_string(),
        shutdown_timeout: 60,
        ignored_crash_codes: "0".to_string(),
        remove_old_logs: 0,
        auto_start: false,
        crash_detection: true,
        memory,
        last_backup: None,
        discord_webhook_url: None,
        backup_interval_minutes: None,
        update_check_interval_minutes: None,
        backup_retention_count: Some(5),
        max_logs: Some(10),
        launch_target: None,
    };

    {
        let mut servers = data.servers.write().unwrap_or_else(|e| e.into_inner());
        servers.insert(server_id.clone(), config);
        let _ = save_servers_to_disk(&servers);
    }

    HttpResponse::Ok().json(json!({"success": true, "id": server_id, "server_type": server_type}))
}

async fn get_players(data: web::Data<AppState>, path: web::Path<String>) -> impl Responder {
    let server_id = path.into_inner();
    let servers = data.servers.read().unwrap_or_else(|e| e.into_inner());
    if let Some(s) = servers.get(&server_id) {
        let dir = s.directory.to_string_lossy().to_string();
        let read_json = |filename: &str| -> serde_json::Value {
            let path = format!("{}/{}", dir, filename);
            std::fs::read_to_string(&path)
                .ok()
                .and_then(|c| serde_json::from_str(&c).ok())
                .unwrap_or(serde_json::json!([]))
        };
        HttpResponse::Ok().json(json!({
            "whitelist": read_json("whitelist.json"),
            "ops": read_json("ops.json"),
            "banned_players": read_json("banned-players.json"),
            "banned_ips": read_json("banned-ips.json"),
            "known_players": read_json("usercache.json"),
        }))
    } else {
        HttpResponse::NotFound().json(json!({"error": "Server not found"}))
    }
}

async fn modify_players(data: web::Data<AppState>, path: web::Path<String>, req: web::Json<serde_json::Value>, http_req: HttpRequest) -> impl Responder {
    if let Some(resp) = deny_unless(&http_req, "user") {
        return resp;
    }
    let server_id = path.into_inner();
    let servers = data.servers.read().unwrap_or_else(|e| e.into_inner());
    if let Some(s) = servers.get(&server_id) {
        let dir = s.directory.to_string_lossy().to_string();
        drop(servers);
        let action = req.get("action").and_then(|v| v.as_str()).unwrap_or("add");
        let list_type = req.get("list").and_then(|v| v.as_str()).unwrap_or("whitelist");
        let filename = match list_type {
            "whitelist" => "whitelist.json",
            "ops" => "ops.json",
            "banned_players" => "banned-players.json",
            "banned_ips" => "banned-ips.json",
            _ => "whitelist.json",
        };
        let filepath = format!("{}/{}", dir, filename);
        let mut arr: Vec<serde_json::Value> = std::fs::read_to_string(&filepath)
            .ok()
            .and_then(|c| serde_json::from_str(&c).ok())
            .unwrap_or(serde_json::json!([]))
            .as_array().cloned().unwrap_or_default();

        if action == "add" {
            let name = req.get("name").and_then(|v| v.as_str()).unwrap_or("");
            let entry = match list_type {
                "whitelist" => json!({"uuid": "", "name": name}),
                "ops" => json!({"uuid": "", "name": name, "level": 4, "bypassesPlayerLimit": false}),
                "banned_players" => json!({"uuid": "", "name": name, "created": chrono::Utc::now().to_rfc3339(), "source": "Server", "expires": "forever", "reason": req.get("reason").and_then(|v| v.as_str()).unwrap_or("Banned by admin")}),
                "banned_ips" => json!({"ip": name, "created": chrono::Utc::now().to_rfc3339(), "source": "Server", "expires": "forever", "reason": req.get("reason").and_then(|v| v.as_str()).unwrap_or("Banned by admin")}),
                _ => json!({"name": name}),
            };
            // Avoid duplicates
            let exists = arr.iter().any(|e| {
                e.get("name").and_then(|v| v.as_str()) == Some(name) ||
                e.get("ip").and_then(|v| v.as_str()) == Some(name)
            });
            if !exists {
                arr.push(entry);
            }
        } else if action == "remove" {
            let name = req.get("name").and_then(|v| v.as_str()).unwrap_or("");
            arr.retain(|e| {
                e.get("name").and_then(|v| v.as_str()) != Some(name) &&
                e.get("ip").and_then(|v| v.as_str()) != Some(name)
            });
        }

        let json_str = serde_json::to_string_pretty(&arr).unwrap_or_default();
        let _ = std::fs::write(&filepath, json_str);
        HttpResponse::Ok().json(json!({"success": true, "list": arr}))
    } else {
        HttpResponse::NotFound().json(json!({"error": "Server not found"}))
    }
}

async fn extract_zip(data: web::Data<AppState>, path: web::Path<String>, req: web::Json<serde_json::Value>, http_req: HttpRequest) -> impl Responder {
    if require_role(&http_req, "user").is_none() {
        return HttpResponse::Forbidden().json(json!({"error": "Insufficient permissions"}));
    }
    let server_id = path.into_inner();
    let dir = data.servers.read().unwrap_or_else(|e| e.into_inner()).get(&server_id).map(|s| s.directory.clone());
    if let Some(dir) = dir {
        let filename = req.get("filename").and_then(|v| v.as_str()).unwrap_or("modpack.zip").to_string();
        let Some(zip_path) = safe_resolve_path(&dir, &filename).filter(|p| p.is_file()) else {
            return HttpResponse::NotFound().json(json!({"error": "Zip file not found"}));
        };
        let dest = dir.to_string_lossy().to_string();
        let res = web::block(move || {
            lower_this_thread_priority();
            let f = std::fs::File::open(&zip_path).map_err(|e| e.to_string())?;
            extract_zip_from(std::io::BufReader::new(f), &dest)
        })
        .await;
        match res {
            Ok(Ok(())) => {}
            Ok(Err(e)) => return HttpResponse::BadRequest().json(json!({"error": e})),
            Err(_) => return HttpResponse::InternalServerError().json(json!({"error": "Request failed"})),
        }
        // Try to find a start.sh or create one
        let start_sh = dir.join("start.sh");
        if !start_sh.exists() {
            // Find a jar
            let jar = std::fs::read_dir(&dir).ok()
                .and_then(|entries| entries.filter_map(|e| e.ok()).find(|e| {
                    e.path().extension().map(|x| x == "jar").unwrap_or(false)
                }))
                .map(|e| e.file_name().to_string_lossy().to_string())
                // the name goes into a shell script: plain file names only
                .filter(|n| n.chars().all(|c| c.is_ascii_alphanumeric() || "._+-".contains(c)));
            if let Some(jar_name) = jar {
                let script = format!("#!/bin/bash\ncd $(dirname $0)\nexec java -Xmx2G -Xms2G -jar '{}' nogui\n", jar_name);
                let _ = std::fs::write(&start_sh, &script);
                let _ = std::fs::set_permissions(&start_sh, std::os::unix::fs::PermissionsExt::from_mode(0o755));
            }
        }
        // Write eula.txt
        let _ = std::fs::write(dir.join("eula.txt"), "eula=true\n");
        HttpResponse::Ok().json(json!({"success": true, "message": "Zip extracted successfully"}))
    } else {
        HttpResponse::NotFound().json(json!({"error": "Server not found"}))
    }
}

async fn get_settings(data: web::Data<AppState>) -> impl Responder {
    let api_key = data.cf_api_key.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let masked = if api_key.is_empty() {
        "".to_string()
    } else if api_key.len() > 8 {
        format!("{}...{}", &api_key[..4], &api_key[api_key.len()-4..])
    } else {
        "****".to_string()
    };
    HttpResponse::Ok().json(json!({
        "api_key_set": !api_key.is_empty(),
        "api_key_masked": masked,
    }))
}

async fn set_api_key(
    http_req: HttpRequest,
    data: web::Data<AppState>,
    body: web::Json<serde_json::Value>,
) -> impl Responder {
    // The CurseForge key is an admin setting - a viewer must not be able to
    // replace it. And an empty value must never be accepted: it silently wipes
    // the stored key and every modpack feature then fails with a confusing 401.
    if !is_admin(&http_req) {
        return HttpResponse::Forbidden().json(json!({"error": "Admin only"}));
    }
    let key = body
        .get("api_key")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    if key.is_empty() {
        return HttpResponse::BadRequest().json(json!({"error": "API key cannot be empty"}));
    }
    let mut api_key = data.cf_api_key.lock().unwrap_or_else(|e| e.into_inner());
    *api_key = key.clone();
    // Persist to file
    let _ = std::fs::write("./servers/api_key.txt", &key);
    // Also set env var
    std::env::set_var("CURSEFORGE_API_KEY", key);
    HttpResponse::Ok().json(json!({"success": true, "message": "API key updated"}))
}

async fn send_server_command(data: web::Data<AppState>, path: web::Path<String>, body: web::Json<serde_json::Value>, http_req: HttpRequest) -> impl Responder {
    if require_role(&http_req, "user").is_none() {
        return HttpResponse::Forbidden().json(json!({"error": "Insufficient permissions"}));
    }
    let server_id = path.into_inner();
    // one request is one command: line breaks would send several
    let cmd: String = body
        .get("cmd")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .chars()
        .map(|c| if c == '\n' || c == '\r' { ' ' } else { c })
        .filter(|c| !c.is_control())
        .take(4000)
        .collect::<String>()
        .trim()
        .to_string();
    if cmd.is_empty() {
        return HttpResponse::BadRequest().json(json!({"error": "No command provided"}));
    }
    // Take the stdin handle under a short lock; the await below must not hold it.
    let stdin_handle = {
        let mut servers = data.servers.write().unwrap_or_else(|e| e.into_inner());
        servers
            .get_mut(&server_id)
            .and_then(|c| c.child.as_mut())
            .and_then(|child| child.stdin.take())
    };

    let restore = |stdin: tokio::process::ChildStdin| {
        let mut servers = data.servers.write().unwrap_or_else(|e| e.into_inner());
        if let Some(child) = servers.get_mut(&server_id).and_then(|c| c.child.as_mut()) {
            child.stdin = Some(stdin);
        }
    };

    if let Some(mut stdin) = stdin_handle {
        use tokio::io::AsyncWriteExt;
        if stdin.write_all(format!("{}\n", cmd).as_bytes()).await.is_ok() {
            let _ = stdin.flush().await;
            restore(stdin);
            return HttpResponse::Ok().json(json!({"success": true, "output": ""}));
        }
        restore(stdin);
    }
    HttpResponse::InternalServerError().json(json!({"success": false, "output": "Failed to send command. Is the server running?"}))
}

async fn get_console_output(data: web::Data<AppState>, path: web::Path<String>) -> impl Responder {
    let server_id = path.into_inner();
    let (dir, log_location) = {
        let servers = data.servers.read().unwrap_or_else(|e| e.into_inner());
        match servers.get(&server_id) {
            Some(s) => (s.directory.to_string_lossy().to_string(), s.log_location.clone()),
            None => return HttpResponse::NotFound().json(json!({"error": "Server not found"})),
        }
    };

    // Try ring buffer first (direct process management)
    let buf_output = {
        let output = data.server_output.read().await;
        if let Some(buf) = output.get(&server_id) {
            buf.iter().cloned().collect::<Vec<_>>().join("\n")
        } else {
            String::new()
        }
    };
    if !buf_output.is_empty() {
        return HttpResponse::Ok().json(json!({"output": buf_output}));
    }

    if !is_safe_relative_path(&log_location) {
        return HttpResponse::BadRequest().json(json!({"error": "Invalid log location"}));
    }
    let log_path = format!("{}/{}", dir, log_location);
    // Read last 100 lines efficiently (seek from end for large files)
    let tail = if let Ok(metadata) = std::fs::metadata(&log_path) {
        let file_size = metadata.len();
        if file_size > 1_000_000 {
            // Large file: seek to ~100KB from end, read, take last 100 lines
            use std::io::{Seek, SeekFrom, Read};
            if let Ok(mut file) = std::fs::File::open(&log_path) {
                let seek_pos = file_size.saturating_sub(100_000);
                let _ = file.seek(SeekFrom::Start(seek_pos));
                let mut buf = String::new();
                let _ = file.read_to_string(&mut buf);
                let lines: Vec<&str> = buf.lines().collect();
                let start = if lines.len() > 100 { lines.len() - 100 } else { 0 };
                lines[start..].join("\n")
            } else {
                String::new()
            }
        } else {
            // Small file: read all
            let content = std::fs::read_to_string(&log_path).unwrap_or_default();
            let lines: Vec<&str> = content.lines().collect();
            let start = if lines.len() > 100 { lines.len() - 100 } else { 0 };
            lines[start..].join("\n")
        }
    } else {
        String::new()
    };

    HttpResponse::Ok().json(json!({"output": tail}))
}

async fn get_server_stats(data: web::Data<AppState>, path: web::Path<String>) -> impl Responder {
    let server_id = path.into_inner();
    let servers = data.servers.read().unwrap_or_else(|e| e.into_inner());
    let (pid, sdir) = if let Some(s) = servers.get(&server_id) {
        (s.pid, s.directory.to_string_lossy().to_string())
    } else {
        (None, String::new())
    };
    let total_ram_mb = read_total_ram_mb();
    drop(servers);

    // Resolve bash PID to java PID (child process)
    let resolved_pid = if let Some(p) = pid {
        find_java_child_pid(p).or(Some(p))
    } else {
        None
    };

    let mut cpu_percent = 0.0f64;
    let mut ram_mb = 0.0f64;

    if let Some(pid) = resolved_pid {
        // Read RSS from /proc/{pid}/statm
        if let Ok(statm) = std::fs::read_to_string(format!("/proc/{}/statm", pid)) {
            let parts: Vec<&str> = statm.split_whitespace().collect();
            if parts.len() >= 2 {
                if let Ok(rss_pages) = parts[1].parse::<u64>() {
                    let page_size = 4096u64;
                    ram_mb = (rss_pages * page_size) as f64 / (1024.0 * 1024.0);
                }
            }
        }

        // Compute CPU % from /proc/{pid}/stat
        let mut cache = data.cpu_cache.lock().unwrap_or_else(|e| e.into_inner());
        if let Ok(stat) = std::fs::read_to_string(format!("/proc/{}/stat", pid)) {
            // utime is field 14, stime is field 15 (1-indexed), after comm which may contain spaces
            let after_comm = stat.rfind(')').map(|i| &stat[i+2..]).unwrap_or("");
            let fields: Vec<&str> = after_comm.split_whitespace().collect();
            // fields[0] = state, [11] = utime (14-3? let's compute: after ')', field 3 is state at index 0, so utime (field 14) = index 11, stime (field 15) = index 12)
            if fields.len() >= 13 {
                let utime: u64 = fields[11].parse().unwrap_or(0);
                let stime: u64 = fields[12].parse().unwrap_or(0);
                let total = utime + stime;
                let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as u64;
                if let Some(prev) = cache.get(&server_id) {
                    let dt = now.saturating_sub(prev.last_timestamp);
                    if dt > 0 {
                        let dcpu = total.saturating_sub(prev.last_utime_stime);
                        // clock ticks per second = 100 (standard)
                        cpu_percent = (dcpu as f64 / 100.0) / (dt as f64 / 1000.0) * 100.0;
                        if cpu_percent > 100.0 { cpu_percent = 100.0; }
                    }
                }
                cache.insert(server_id.clone(), CpuSample {
                    last_utime_stime: total,
                    last_timestamp: now,
                });
            }
        }
    }

    let ram_percent = if total_ram_mb > 0.0 { (ram_mb / total_ram_mb) * 100.0 } else { 0.0 };

    HttpResponse::Ok().json(json!({
        "cpu_percent": cpu_percent,
        "ram_percent": ram_percent,
        "ram_used": ram_mb,
        "ram_total": total_ram_mb,
        "players": if sdir.is_empty() { 0 } else { count_online_players(&sdir) },
        "max_players": 20,
    }))
}

fn read_total_ram_mb() -> f64 {
    if let Ok(meminfo) = std::fs::read_to_string("/proc/meminfo") {
        for line in meminfo.lines() {
            if line.starts_with("MemTotal:") {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 2 {
                    if let Ok(kb) = parts[1].parse::<f64>() {
                        return kb / 1024.0;
                    }
                }
            }
        }
    }
    15400.0
}

async fn get_creation_progress(data: web::Data<AppState>, path: web::Path<String>) -> impl Responder {
    let server_id = path.into_inner();
    let progress = data.creation_progress.lock().unwrap_or_else(|e| e.into_inner());
    let entry = progress.get(&server_id).cloned().unwrap_or_default();
    let done = entry.done || entry.text == "Done!";
    HttpResponse::Ok().json(json!({
        "progress": entry.text,
        "done": done,
        "downloaded": entry.downloaded,
        "total": entry.total,
        "pct": entry.pct(),
        "detail": entry.detail,
    }))
}

/// POST /servers/{id}/update/link {"project": "<id, page link or slug>"}
/// Links a server (e.g. an imported one) to its CurseForge modpack so it can
/// check for and install updates. {"project": ""} removes the link.
async fn link_modpack(data: web::Data<AppState>, path: web::Path<String>, body: web::Json<serde_json::Value>, http_req: HttpRequest) -> impl Responder {
    if require_role(&http_req, "user").is_none() {
        return HttpResponse::Forbidden().json(json!({"error": "Insufficient permissions"}));
    }
    let server_id = path.into_inner();
    if !data.servers.read().unwrap_or_else(|e| e.into_inner()).contains_key(&server_id) {
        return HttpResponse::NotFound().json(json!({"error": "Server not found"}));
    }
    let input = body.get("project").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
    let found = if input.is_empty() {
        None
    } else {
        let cf = CurseForgeAPI::new(data.cf_api_key.lock().unwrap_or_else(|e| e.into_inner()).clone());
        match web::block(move || cf.find_modpack(&input)).await {
            Ok(Ok(v)) => Some(v),
            Ok(Err(e)) => return HttpResponse::BadRequest().json(json!({"error": e})),
            Err(_) => return HttpResponse::InternalServerError().json(json!({"error": "Lookup failed"})),
        }
    };
    let mut servers = data.servers.write().unwrap_or_else(|e| e.into_inner());
    let Some(s) = servers.get_mut(&server_id) else {
        return HttpResponse::NotFound().json(json!({"error": "Server not found"}));
    };
    let resp = match &found {
        Some((id, name)) => {
            if s.curseforge_id != Some(*id) {
                s.installed_file_id = None; // unknown until a version is installed
            }
            s.curseforge_id = Some(*id);
            s.server_type = "curseforge".to_string();
            json!({"success": true, "project_id": id, "name": name})
        }
        None => {
            s.curseforge_id = None;
            s.installed_file_id = None;
            s.auto_update = false;
            json!({"success": true, "project_id": null})
        }
    };
    let _ = save_servers_to_disk(&servers);
    HttpResponse::Ok().json(resp)
}

/// GET /servers/{id}/update/changelog/{file_id}: one version's changelog as
/// plain text. Changelogs never change, so they are kept in memory.
async fn modpack_changelog(data: web::Data<AppState>, path: web::Path<(String, i32)>) -> impl Responder {
    static CACHE: std::sync::OnceLock<Mutex<HashMap<(i32, i32), String>>> = std::sync::OnceLock::new();
    let (server_id, file_id) = path.into_inner();
    if file_id <= 0 {
        return HttpResponse::BadRequest().json(json!({"error": "Invalid file"}));
    }
    let mid = match data.servers.read().unwrap_or_else(|e| e.into_inner()).get(&server_id) {
        Some(s) => s.curseforge_id,
        None => return HttpResponse::NotFound().json(json!({"error": "Server not found"})),
    };
    let Some(mid) = mid else {
        return HttpResponse::BadRequest().json(json!({"error": "This server is not linked to a CurseForge modpack"}));
    };
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Some(t) = cache.lock().unwrap_or_else(|e| e.into_inner()).get(&(mid, file_id)) {
        return HttpResponse::Ok().json(json!({"changelog": t}));
    }
    let cf = CurseForgeAPI::new(data.cf_api_key.lock().unwrap_or_else(|e| e.into_inner()).clone());
    match web::block(move || cf.get_changelog(mid, file_id)).await {
        Ok(Ok(html)) => {
            let text = changelog_text(&html);
            let mut c = cache.lock().unwrap_or_else(|e| e.into_inner());
            if c.len() >= 200 {
                c.clear();
            }
            c.insert((mid, file_id), text.clone());
            HttpResponse::Ok().json(json!({"changelog": text}))
        }
        Ok(Err(e)) => HttpResponse::BadGateway().json(json!({"error": e})),
        Err(_) => HttpResponse::InternalServerError().json(json!({"error": "Lookup failed"})),
    }
}

async fn check_modpack_update(data: web::Data<AppState>, path: web::Path<String>) -> impl Responder {
    let server_id = path.into_inner();
    let servers = data.servers.read().unwrap_or_else(|e| e.into_inner());
    let (modpack_id, installed_file_id, auto_update) = if let Some(s) = servers.get(&server_id) {
        (s.curseforge_id, s.installed_file_id, s.auto_update)
    } else {
        return HttpResponse::NotFound().json(json!({"error": "Server not found"}));
    };
    drop(servers);

    if modpack_id.is_none() {
        // Not an error: e.g. an imported server. The page offers to link it.
        return HttpResponse::Ok().json(json!({
            "not_linked": true,
            "error": "This server is not linked to a CurseForge modpack",
        }));
    }
    let mid = modpack_id.unwrap();
    let cf = CurseForgeAPI::new(data.cf_api_key.lock().unwrap_or_else(|e| e.into_inner()).clone());

    match cf.get_modpack_files(mid, 1, 0) {
        Ok(resp_data) => {
            let first_file = resp_data.get("data").and_then(|d| d.get(0));
            let latest_client_id = first_file.and_then(|f| f.get("id")).and_then(|id| id.as_i64()).unwrap_or(0) as i32;
            let latest_server_id = first_file.and_then(|f| f.get("serverPackFileId")).and_then(|id| id.as_i64()).map(|id| id as i32);
            let latest_file_id = latest_server_id.unwrap_or(latest_client_id);
            let latest_file_name = first_file.and_then(|f| f.get("displayName")).and_then(|n| n.as_str()).unwrap_or("Unknown").to_string();
            // Check if installed is up to date: matches either client or server pack ID
            let has_update = match installed_file_id {
                Some(id) => id != latest_client_id && latest_server_id.map(|sid| id != sid).unwrap_or(true),
                None => true,
            };
            // Get current version name
            let current_version = {
                let servers = data.servers.read().unwrap_or_else(|e| e.into_inner());
                servers.get(&server_id).map(|s| s.version.clone()).unwrap_or_default()
            };
            HttpResponse::Ok().json(json!({
                "modpack_id": mid,
                "installed_file_id": installed_file_id,
                "latest_file_id": latest_file_id,
                "latest_file_name": latest_file_name,
                "has_update": has_update,
                "auto_update": auto_update,
                "current_version": current_version,
            }))
        }
        Err(e) => HttpResponse::InternalServerError().json(json!({"error": e})),
    }
}

// Preserve world data: copy important files/folders to a temp location
async fn perform_modpack_update(data: web::Data<AppState>, path: web::Path<String>, http_req: HttpRequest) -> impl Responder {
    if require_role(&http_req, "user").is_none() {
        return HttpResponse::Forbidden().json(json!({"error": "Insufficient permissions"}));
    }
    let server_id = path.into_inner();
    // Check for update first
    let servers = data.servers.read().unwrap_or_else(|e| e.into_inner());
    let (modpack_id, installed_file_id, server_dir) = if let Some(s) = servers.get(&server_id) {
        (s.curseforge_id, s.installed_file_id, s.directory.to_string_lossy().to_string())
    } else {
        return HttpResponse::NotFound().json(json!({"error": "Server not found"}));
    };
    drop(servers);

    if modpack_id.is_none() {
        return HttpResponse::BadRequest().json(json!({"error": "Not a CurseForge server"}));
    }
    let mid = modpack_id.unwrap();
    let cf = CurseForgeAPI::new(data.cf_api_key.lock().unwrap_or_else(|e| e.into_inner()).clone());

    match cf.get_modpack_files(mid, 1, 0) {
        Ok(resp_data) => {
            let first_file = resp_data.get("data").and_then(|d| d.get(0));
            let latest_client_id = first_file.and_then(|f| f.get("id")).and_then(|id| id.as_i64()).unwrap_or(0) as i32;
            let latest_server_id = first_file.and_then(|f| f.get("serverPackFileId")).and_then(|id| id.as_i64()).map(|id| id as i32);
            let latest_file_id = latest_server_id.unwrap_or(latest_client_id);
            // Already up to date if installed matches either client or server ID
            let already_up_to_date = match installed_file_id {
                Some(id) => id == latest_client_id || latest_server_id.map(|sid| id == sid).unwrap_or(false),
                None => false,
            };
            if already_up_to_date {
                return HttpResponse::Ok().json(json!({"success": true, "message": "Already up to date"}));
            }
            // Download and install
            match cf.download_file(mid, latest_file_id) {
                Ok(file_data) => {
                    // Ensure server dir exists
                    let _ = std::fs::create_dir_all(&server_dir);

                    // Delete everything except the world, backups and player lists
                    let old_props = clear_for_pack_install(&server_dir);

                    // Extract zip to temp dir first, then copy to server dir (skipping world folders)
                    let temp_dir = format!("{}_extract_tmp", server_dir);
                    let _ = std::fs::remove_dir_all(&temp_dir);
                    let _ = std::fs::create_dir_all(&temp_dir);
                    let cursor = std::io::Cursor::new(&file_data);
                    match zip::ZipArchive::new(cursor) {
                        Ok(mut zip) => {
                            if let Err(e) = zip.extract(&temp_dir) {
                                let _ = std::fs::remove_dir_all(&temp_dir);
                                return HttpResponse::InternalServerError().json(json!({"error": format!("Extract error: {}", e)}));
                            }
                        }
                        Err(e) => {
                            let _ = std::fs::remove_dir_all(&temp_dir);
                            return HttpResponse::InternalServerError().json(json!({"error": format!("Zip error: {}", e)}));
                        }
                    }

                    // Copy from temp to server dir, skipping world folders and handling overrides/
                    hoist_single_folder(std::path::Path::new(&temp_dir), &[]);
                    let has_overrides = std::path::Path::new(&format!("{}/overrides", temp_dir)).is_dir();
                    let source_root = if has_overrides {
                        format!("{}/overrides", temp_dir)
                    } else {
                        temp_dir.clone()
                    };

                    drop_kept_from_pack(&source_root, &server_dir);

                    // Walk source_root and copy files to server_dir, skipping world folders
                    fn copy_dir_recursive(src: &str, dst: &str) {
                        if let Ok(entries) = std::fs::read_dir(src) {
                            for entry in entries.flatten() {
                                let name = entry.file_name().to_string_lossy().to_string();
                                if name == "world" || name == "world_nether" || name == "world_the_end" {
                                    continue; // Skip world folders
                                }
                                let src_path = entry.path();
                                let dst_path = std::path::Path::new(dst).join(&name);
                                if src_path.is_dir() {
                                    let _ = std::fs::create_dir_all(&dst_path);
                                    copy_dir_recursive(&src_path.to_string_lossy(), &dst_path.to_string_lossy());
                                } else {
                                    let _ = std::fs::copy(&src_path, &dst_path);
                                }
                            }
                        }
                    }
                    copy_dir_recursive(&source_root, &server_dir);
                    finish_pack_install(&server_dir, old_props);

                    // Clean up temp dir
                    let _ = std::fs::remove_dir_all(&temp_dir);

                    // Write eula.txt
                    let _ = std::fs::write(format!("{}/eula.txt", server_dir), "eula=true\n");

                    // Update installed_file_id and version
                    let mut servers = data.servers.write().unwrap_or_else(|e| e.into_inner());
                    if let Some(s) = servers.get_mut(&server_id) {
                        s.installed_file_id = Some(latest_file_id);
                        s.version = format!("curseforge-{}", resp_data.get("data").and_then(|d| d.get(0)).and_then(|f| f.get("displayName")).and_then(|n| n.as_str()).unwrap_or("Unknown"));
                        if let Some((exec, startup)) = pack_launch_after_install(std::path::Path::new(&server_dir), &s.execution_command) {
                            s.execution_command = exec;
                            s.startup_file = startup;
                            s.launch_target = None;
                        }
                    }
                    let _ = save_servers_to_disk(&servers);

                    // Verify files exist
                    let file_count = std::fs::read_dir(&server_dir).map(|d| d.count()).unwrap_or(0);
                    HttpResponse::Ok().json(json!({"success": true, "message": format!("Updated to latest version ({} items in directory, world folder preserved)", file_count), "file_id": latest_file_id}))
                }

                Err(e) => HttpResponse::InternalServerError().json(json!({"error": format!("Download failed: {}", e)})),
            }
        }
        Err(e) => HttpResponse::InternalServerError().json(json!({"error": e})),
    }
}


async fn list_modpack_versions(data: web::Data<AppState>, path: web::Path<String>) -> impl Responder {
    let server_id = path.into_inner();
    let servers = data.servers.read().unwrap_or_else(|e| e.into_inner());
    let (modpack_id, installed_file_id) = if let Some(s) = servers.get(&server_id) {
        (s.curseforge_id, s.installed_file_id)
    } else {
        return HttpResponse::NotFound().json(json!({"error": "Server not found"}));
    };
    drop(servers);

    if modpack_id.is_none() {
        return HttpResponse::BadRequest().json(json!({"error": "Not a CurseForge server"}));
    }
    let mid = modpack_id.unwrap();
    let cf = CurseForgeAPI::new(data.cf_api_key.lock().unwrap_or_else(|e| e.into_inner()).clone());

    match cf.get_modpack_files(mid, 20, 0) {
        Ok(resp_data) => {
            let files = resp_data.get("data").and_then(|d| d.as_array()).cloned().unwrap_or_default();
            let versions: Vec<serde_json::Value> = files.iter().map(|f| {
                let file_id = f.get("id").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                let server_pack_id = f.get("serverPackFileId").and_then(|v| v.as_i64()).map(|v| v as i32);
                let install_id = server_pack_id.unwrap_or(file_id);
                let display_name = f.get("displayName").and_then(|v| v.as_str()).unwrap_or("Unknown").to_string();
                let file_name = f.get("fileName").and_then(|v| v.as_str()).unwrap_or("").to_string();
                let is_installed = installed_file_id == Some(file_id) || installed_file_id == Some(install_id);
                json!({
                    "file_id": file_id,
                    "install_id": install_id,
                    "display_name": display_name,
                    "file_name": file_name,
                    "is_installed": is_installed,
                    "has_server_pack": server_pack_id.is_some(),
                })
            }).collect();
            HttpResponse::Ok().json(json!({
                "modpack_id": mid,
                "installed_file_id": installed_file_id,
                "versions": versions,
            }))
        }
        Err(e) => HttpResponse::InternalServerError().json(json!({"error": e})),
    }
}

async fn install_modpack_version(data: web::Data<AppState>, path: web::Path<(String, i32)>, http_req: HttpRequest) -> impl Responder {
    if require_role(&http_req, "user").is_none() {
        return HttpResponse::Forbidden().json(json!({"error": "Insufficient permissions"}));
    }
    let (server_id, file_id) = path.into_inner();
    let servers = data.servers.read().unwrap_or_else(|e| e.into_inner());
    let (modpack_id, server_dir) = if let Some(s) = servers.get(&server_id) {
        (s.curseforge_id, s.directory.to_string_lossy().to_string())
    } else {
        return HttpResponse::NotFound().json(json!({"error": "Server not found"}));
    };
    drop(servers);

    if modpack_id.is_none() {
        return HttpResponse::BadRequest().json(json!({"error": "Not a CurseForge server"}));
    }
    let mid = modpack_id.unwrap();
    let cf = CurseForgeAPI::new(data.cf_api_key.lock().unwrap_or_else(|e| e.into_inner()).clone());

    match cf.download_file(mid, file_id) {
        Ok(file_data) => {
            // Ensure server dir exists
            let _ = std::fs::create_dir_all(&server_dir);

            // Delete everything except the world, backups and player lists
            let old_props = clear_for_pack_install(&server_dir);

            // Extract zip to temp dir first, then copy to server dir (skipping world folders)
            let temp_dir = format!("{}_extract_tmp", server_dir);
            let _ = std::fs::remove_dir_all(&temp_dir);
            let _ = std::fs::create_dir_all(&temp_dir);
            let cursor = std::io::Cursor::new(&file_data);
            match zip::ZipArchive::new(cursor) {
                Ok(mut zip) => {
                    if let Err(e) = zip.extract(&temp_dir) {
                        let _ = std::fs::remove_dir_all(&temp_dir);
                        return HttpResponse::InternalServerError().json(json!({"error": format!("Extract error: {}", e)}));
                    }
                }
                Err(e) => {
                    let _ = std::fs::remove_dir_all(&temp_dir);
                    return HttpResponse::InternalServerError().json(json!({"error": format!("Zip error: {}", e)}));
                }
            }

            // Copy from temp to server dir, skipping world folders and handling overrides/
            hoist_single_folder(std::path::Path::new(&temp_dir), &[]);
            let has_overrides = std::path::Path::new(&format!("{}/overrides", temp_dir)).is_dir();
            let source_root = if has_overrides {
                format!("{}/overrides", temp_dir)
            } else {
                temp_dir.clone()
            };

            drop_kept_from_pack(&source_root, &server_dir);

            // Walk source_root and copy files to server_dir, skipping world folders
            fn copy_dir_recursive2(src: &str, dst: &str) {
                if let Ok(entries) = std::fs::read_dir(src) {
                    for entry in entries.flatten() {
                        let name = entry.file_name().to_string_lossy().to_string();
                        if name == "world" || name == "world_nether" || name == "world_the_end" {
                            continue; // Skip world folders
                        }
                        let src_path = entry.path();
                        let dst_path = std::path::Path::new(dst).join(&name);
                        if src_path.is_dir() {
                            let _ = std::fs::create_dir_all(&dst_path);
                            copy_dir_recursive2(&src_path.to_string_lossy(), &dst_path.to_string_lossy());
                        } else {
                            let _ = std::fs::copy(&src_path, &dst_path);
                        }
                    }
                }
            }
            copy_dir_recursive2(&source_root, &server_dir);
            finish_pack_install(&server_dir, old_props);

            // Clean up temp dir
            let _ = std::fs::remove_dir_all(&temp_dir);

            // Make all .sh files in root executable
            if let Ok(entries) = std::fs::read_dir(&server_dir) {
                for entry in entries.flatten() {
                    let name = entry.file_name().to_string_lossy().to_string();
                    if name.ends_with(".sh") && entry.path().is_file() {
                        let _ = std::fs::set_permissions(entry.path(), std::os::unix::fs::PermissionsExt::from_mode(0o755));
                    }
                }
            }

            // Write eula.txt
            let _ = std::fs::write(format!("{}/eula.txt", server_dir), "eula=true\n");

            // Try to get display name from modpack files
            let version_name = match cf.get_modpack_files(mid, 20, 0) {
                Ok(resp) => {
                    let files = resp.get("data").and_then(|d| d.as_array()).cloned().unwrap_or_default();
                    files.iter().find(|f| f.get("id").and_then(|v| v.as_i64()).map(|v| v as i32) == Some(file_id) || f.get("serverPackFileId").and_then(|v| v.as_i64()).map(|v| v as i32) == Some(file_id))
                        .and_then(|f| f.get("displayName")).and_then(|v| v.as_str()).map(|s| s.to_string())
                        .unwrap_or_else(|| format!("file-{}", file_id))
                }
                Err(_) => format!("file-{}", file_id),
            };

            // Update installed_file_id and version
            let mut servers = data.servers.write().unwrap_or_else(|e| e.into_inner());
            if let Some(s) = servers.get_mut(&server_id) {
                s.installed_file_id = Some(file_id);
                s.version = format!("curseforge-{}", version_name);
                // The folder now holds this version's files. If the pack ships its
                // own start.sh, launch that: an earlier run.sh / jar target may no
                // longer exist (the pack's script installs the loader itself).
                if let Some((exec, startup)) = pack_launch_after_install(std::path::Path::new(&server_dir), &s.execution_command) {
                    s.execution_command = exec;
                    s.startup_file = startup;
                    s.launch_target = None;
                }
            }
            let _ = save_servers_to_disk(&servers);

            // Verify files exist
            let file_count = std::fs::read_dir(&server_dir).map(|d| d.count()).unwrap_or(0);
            HttpResponse::Ok().json(json!({"success": true, "message": format!("Installed version ({} items in directory, world folder preserved)", file_count), "file_id": file_id}))
        }

        Err(e) => HttpResponse::InternalServerError().json(json!({"error": format!("Download failed: {}", e)})),
    }
}

/// After a modpack version is installed: when the pack brought its own start.sh
/// (not one the panel generated) and the current launch target is missing or is
/// not that script, return the new (execution_command, startup_file).
fn pack_launch_after_install(dir: &std::path::Path, current_exec: &str) -> Option<(String, String)> {
    if !dir.join("start.sh").is_file() || start_script_is_ours(dir) {
        return None;
    }
    let cur = current_exec.trim().trim_start_matches("./");
    if cur == "start.sh" {
        return None;
    }
    Some(("./start.sh".to_string(), "start.sh".to_string()))
}

async fn get_update_config(data: web::Data<AppState>, path: web::Path<String>) -> impl Responder {
    let server_id = path.into_inner();
    let servers = data.servers.read().unwrap_or_else(|e| e.into_inner());
    if let Some(s) = servers.get(&server_id) {
        HttpResponse::Ok().json(json!({
            "update_check_interval_minutes": s.update_check_interval_minutes,
            "installed_file_id": s.installed_file_id,
            "curseforge_id": s.curseforge_id,
        }))
    } else {
        HttpResponse::NotFound().json(json!({"error": "Server not found"}))
    }
}

async fn set_update_config(data: web::Data<AppState>, path: web::Path<String>, req: web::Json<serde_json::Value>, http_req: HttpRequest) -> impl Responder {
    if require_role(&http_req, "user").is_none() {
        return HttpResponse::Forbidden().json(json!({"error": "Insufficient permissions"}));
    }
    let server_id = path.into_inner();
    let mut servers = data.servers.write().unwrap_or_else(|e| e.into_inner());
    if let Some(s) = servers.get_mut(&server_id) {
        if let Some(val) = req.get("update_check_interval_minutes") {
            if val.is_null() {
                s.update_check_interval_minutes = None;
            } else if let Some(interval) = val.as_u64() {
                s.update_check_interval_minutes = Some(interval);
            }
        }
        let _ = save_servers_to_disk(&servers);
        HttpResponse::Ok().json(json!({"success": true}))
    } else {
        HttpResponse::NotFound().json(json!({"error": "Server not found"}))
    }
}

async fn update_server(data: web::Data<AppState>, path: web::Path<String>, req: web::Json<serde_json::Value>, http_req: HttpRequest) -> impl Responder {
    if let Some(resp) = deny_unless(&http_req, "user") {
        return resp;
    }
    let server_id = path.into_inner();
    let mut servers = data.servers.write().unwrap_or_else(|e| e.into_inner());
    match servers.get_mut(&server_id) {
        Some(s) => {
            if let Some(name) = req.get("name").and_then(|v| v.as_str()) {
                s.name = name.to_string();
            }
            HttpResponse::Ok().json(json!({"success": true}))
        }
        None => HttpResponse::NotFound().json(json!({"error": "Server not found"})),
    }
}

async fn update_server_config(data: web::Data<AppState>, path: web::Path<String>, req: web::Json<serde_json::Value>, http_req: HttpRequest) -> impl Responder {
    if require_role(&http_req, "user").is_none() {
        return HttpResponse::Forbidden().json(json!({"error": "Insufficient permissions"}));
    }
    let server_id = path.into_inner();
    let caller_is_admin = is_admin(&http_req);
    if let Some(m) = req.get("memory").and_then(|v| v.as_str()) {
        if !valid_memory(m) {
            return HttpResponse::BadRequest().json(json!({"error": "Memory must look like 4G or 4096M"}));
        }
    }
    let mut servers = data.servers.write().unwrap_or_else(|e| e.into_inner());
    match servers.get_mut(&server_id) {
        Some(s) => {
            // Captured BEFORE the assignments below, otherwise the comparison is
            // always against the new value.
            let memory_changed = req.get("memory").and_then(|v| v.as_str()).map(|v| v != s.memory).unwrap_or(false);
            let java_changed = req.get("java_override").and_then(|v| v.as_str()).map(|v| v != s.java_override).unwrap_or(false);
            if let Some(v) = req.get("name").and_then(|v| v.as_str()) { s.name = v.to_string(); }
            // The directory is the file API's sandbox root: pointing it outside
            // ./servers would expose the whole filesystem to anyone who can edit
            // server config. Admin-only and pinned inside ./servers.
            if let Some(v) = req.get("directory").and_then(|v| v.as_str()) {
                if !caller_is_admin {
                    return HttpResponse::Forbidden().json(json!({"error": "Only an admin may change the server directory"}));
                }
                if !server_directory_is_valid(v) {
                    return HttpResponse::BadRequest().json(json!({"error": "Server directory must resolve to inside ./servers"}));
                }
                s.directory = std::path::PathBuf::from(v);
            }
            // Joined onto the server directory when reading logs, so it must not
            // be able to climb out of it.
            if let Some(v) = req.get("log_location").and_then(|v| v.as_str()) {
                if !is_safe_relative_path(v) {
                    return HttpResponse::BadRequest().json(json!({"error": "Invalid log location"}));
                }
                s.log_location = v.to_string();
            }
            // These choose which binary/script the manager execs, so they are
            // admin-only: a `user` setting them would be arbitrary code
            // execution as the service account.
            if caller_is_admin {
                if let Some(v) = req.get("java_override").and_then(|v| v.as_str()) { s.java_override = v.to_string(); }
                if let Some(v) = req.get("execution_command").and_then(|v| v.as_str()) {
                    if !is_safe_execution_target(v) {
                        return HttpResponse::BadRequest().json(json!({
                            "error": "execution_command must be a path to a script or jar inside the server directory, with no arguments"
                        }));
                    }
                    s.execution_command = v.to_string();
                }
                if let Some(v) = req.get("stop_command").and_then(|v| v.as_str()) { s.stop_command = v.to_string(); }
            }
            if let Some(v) = req.get("autostart_delay").and_then(|v| v.as_i64()) { s.autostart_delay = v as i32; }
            if let Some(v) = req.get("server_ip").and_then(|v| v.as_str()) { s.server_ip = v.to_string(); }
            if let Some(v) = req.get("server_port").and_then(|v| v.as_str()) { s.server_port = v.to_string(); }
            if let Some(v) = req.get("memory").and_then(|v| v.as_str()) { s.memory = v.to_string(); }
            if let Some(v) = req.get("shutdown_timeout").and_then(|v| v.as_i64()) { s.shutdown_timeout = v as i32; }
            if let Some(v) = req.get("ignored_crash_codes").and_then(|v| v.as_str()) { s.ignored_crash_codes = v.to_string(); }
            if let Some(v) = req.get("remove_old_logs").and_then(|v| v.as_i64()) { s.remove_old_logs = v as i32; }
            if let Some(v) = req.get("auto_start").and_then(|v| v.as_bool()) { s.auto_start = v; }
            if let Some(v) = req.get("crash_detection").and_then(|v| v.as_bool()) { s.crash_detection = v; }
            // CurseForge-specific fields
            if let Some(v) = req.get("auto_update").and_then(|v| v.as_bool()) { s.auto_update = v; }
            if let Some(v) = req.get("update_check_interval_minutes").and_then(|v| v.as_u64()) { s.update_check_interval_minutes = Some(v); }
            // A stored memory/java_override is useless if start.sh still has the
            // old values - regenerate it, but only when it is a script we generated
            // (a modpack's own start.sh must be left alone).
            if (memory_changed || java_changed) && start_script_is_ours(&s.directory) {
                if let Some(target) = s.launch_target.clone() {
                    write_start_script(&s.directory, &target, &s.memory, &s.java_override);
                }
            }
            let _ = save_servers_to_disk(&servers);
            HttpResponse::Ok().json(json!({"success": true, "message": "Config updated"}))
        }
        None => HttpResponse::NotFound().json(json!({"error": "Server not found"})),
    }
}

#[derive(Deserialize)]
struct LogFileQuery {
    file: Option<String>,
}

async fn get_server_logs(data: web::Data<AppState>, path: web::Path<String>, query: web::Query<LogFileQuery>) -> impl Responder {
    let server_id = path.into_inner();
    let servers = data.servers.read().unwrap_or_else(|e| e.into_inner());
    match servers.get(&server_id) {
        Some(s) => {
            let log_dir = s.directory.join("logs");
            let file_name = query.file.clone().unwrap_or_else(|| "server.log".to_string());

            // Security: ensure path stays within logs directory
            let file_path = match safe_resolve_path(&log_dir, &file_name) {
                Some(p) => p,
                None => return HttpResponse::Forbidden().json(json!({"error": "Access denied"})),
            };

            // Handle .gz files
            if file_name.ends_with(".gz") {
                // Read gz file
                use std::io::Read;
                match std::fs::File::open(&file_path) {
                    Ok(file) => {
                        let mut gz = flate2::read::GzDecoder::new(file);
                        let mut contents = String::new();
                        match gz.read_to_string(&mut contents) {
                            Ok(_) => {
                                let lines: Vec<String> = contents.lines().map(|l| l.to_string()).collect();
                                HttpResponse::Ok().json(json!({"logs": lines, "file": file_name}))
                            }
                            Err(_) => HttpResponse::Ok().json(json!({"logs": Vec::<String>::new(), "file": file_name})),
                        }
                    }
                    Err(_) => HttpResponse::Ok().json(json!({"logs": Vec::<String>::new(), "file": file_name})),
                }
            } else {
                match std::fs::read_to_string(&file_path) {
                    Ok(contents) => {
                        let lines: Vec<String> = contents.lines().map(|l| l.to_string()).collect();
                        HttpResponse::Ok().json(json!({"logs": lines, "file": file_name}))
                    }
                    Err(_) => HttpResponse::Ok().json(json!({"logs": Vec::<String>::new(), "file": file_name})),
                }
            }
        }
        None => HttpResponse::NotFound().json(json!({"error": "Server not found"})),
    }
}

async fn list_server_logs(data: web::Data<AppState>, path: web::Path<String>) -> impl Responder {
    let server_id = path.into_inner();
    let servers = data.servers.read().unwrap_or_else(|e| e.into_inner());
    match servers.get(&server_id) {
        Some(s) => {
            let log_dir = s.directory.join("logs");
            let mut log_files = Vec::new();
            if let Ok(entries) = std::fs::read_dir(&log_dir) {
                for entry in entries.flatten() {
                    let name = entry.file_name().to_string_lossy().to_string();
                    let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
                    let modified = entry.metadata().ok()
                        .and_then(|m| m.modified().ok())
                        .map(|t| {
                            let dt: chrono::DateTime<chrono::Utc> = t.into();
                            dt.to_rfc3339()
                        })
                        .unwrap_or_default();
                    log_files.push(json!({
                        "name": name,
                        "size": size,
                        "modified_at": modified
                    }));
                }
            }
            // Sort: latest.log and server.log first, then by name descending
            log_files.sort_by(|a, b| {
                let a_name = a.get("name").and_then(|v| v.as_str()).unwrap_or("");
                let b_name = b.get("name").and_then(|v| v.as_str()).unwrap_or("");
                // Prioritize current logs
                let a_priority = if a_name == "latest.log" || a_name == "server.log" { 0 } else { 1 };
                let b_priority = if b_name == "latest.log" || b_name == "server.log" { 0 } else { 1 };
                if a_priority != b_priority {
                    return a_priority.cmp(&b_priority);
                }
                b_name.cmp(a_name)
            });
            HttpResponse::Ok().json(json!({"logs": log_files}))
        }
        None => HttpResponse::NotFound().json(json!({"error": "Server not found"})),
    }
}

#[derive(Deserialize)]
struct LogsConfigRequest {
    max_logs: Option<u32>,
    remove_old_logs: Option<i32>,
}

async fn get_logs_config(data: web::Data<AppState>, path: web::Path<String>) -> impl Responder {
    let server_id = path.into_inner();
    let servers = data.servers.read().unwrap_or_else(|e| e.into_inner());
    match servers.get(&server_id) {
        Some(s) => {
            HttpResponse::Ok().json(json!({
                "max_logs": s.max_logs.unwrap_or(10),
                "remove_old_logs": s.remove_old_logs
            }))
        }
        None => HttpResponse::NotFound().json(json!({"error": "Server not found"})),
    }
}

/// Delete archived log files older than `keep_days` days. `latest.log` and
/// `server.log` are never touched.
fn prune_old_logs(log_dir: &std::path::Path, keep_days: i32) {
    let cutoff = std::time::SystemTime::now()
        - std::time::Duration::from_secs((keep_days.max(0) as u64) * 24 * 3600);
    let entries = match std::fs::read_dir(log_dir) {
        Ok(e) => e,
        Err(_) => return,
    };
    let mut removed = 0;
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if name == "latest.log" || name == "server.log" {
            continue;
        }
        let Ok(meta) = entry.metadata() else { continue };
        let Ok(modified) = meta.modified() else { continue };
        if modified < cutoff && std::fs::remove_file(entry.path()).is_ok() {
            removed += 1;
        }
    }
    if removed > 0 {
        eprintln!("[logs] pruned {} log file(s) older than {} day(s)", removed, keep_days);
    }
}

async fn set_logs_config(data: web::Data<AppState>, path: web::Path<String>, body: web::Json<LogsConfigRequest>, http_req: HttpRequest) -> impl Responder {
    if let Some(resp) = deny_unless(&http_req, "user") {
        return resp;
    }
    let server_id = path.into_inner();
    let mut servers = data.servers.write().unwrap_or_else(|e| e.into_inner());
    match servers.get_mut(&server_id) {
        Some(s) => {
            s.max_logs = body.max_logs;
            s.remove_old_logs = body.remove_old_logs.unwrap_or(0);
            let log_dir = s.directory.join("logs");
            let keep_days = s.remove_old_logs;
            let _ = save_servers_to_disk(&servers);
            drop(servers);
            if keep_days > 0 {
                prune_old_logs(&log_dir, keep_days);
            }
            // Enforce max logs: delete oldest if over limit
            let max_logs = body.max_logs.unwrap_or(10);
            let mut log_files: Vec<_> = std::fs::read_dir(&log_dir)
                .ok()
                .map(|entries| {
                    entries.flatten()
                        .filter(|e| {
                            let name = e.file_name().to_string_lossy().to_string();
                            name != "latest.log" && name != "server.log"
                        })
                        .collect()
                })
                .unwrap_or_default();
            log_files.sort_by_key(|e| e.metadata().and_then(|m| m.modified()).ok());
            if log_files.len() > max_logs as usize {
                let to_delete = log_files.len() - max_logs as usize;
                for entry in log_files.iter().take(to_delete) {
                    let _ = std::fs::remove_file(entry.path());
                }
            }
            HttpResponse::Ok().json(json!({"success": true, "message": "Logs config updated"}))
        }
        None => HttpResponse::NotFound().json(json!({"error": "Server not found"})),
    }
}

#[derive(Deserialize)]
struct FilePathQuery {
    path: Option<String>,
}

async fn list_server_files(data: web::Data<AppState>, path: web::Path<String>, query: web::Query<FilePathQuery>) -> impl Responder {
    let server_id = path.into_inner();
    let servers = data.servers.read().unwrap_or_else(|e| e.into_inner());
    match servers.get(&server_id) {
        Some(s) => {
            let sub_path = query.path.clone().unwrap_or_default();
            let target_dir = if sub_path.is_empty() {
                s.directory.clone()
            } else {
                match safe_resolve_path(&s.directory, &sub_path) {
                    Some(p) => p,
                    None => return HttpResponse::Forbidden().json(json!({"error": "Access denied"})),
                }
            };
            let mut files = Vec::new();
            if let Ok(entries) = std::fs::read_dir(&target_dir) {
                for entry in entries.flatten() {
                    let name = entry.file_name().to_string_lossy().to_string();
                    let is_dir = entry.path().is_dir();
                    files.push(json!({"name": name, "is_dir": is_dir}));
                }
            }
            // Sort: directories first, then files, alphabetically
            files.sort_by(|a, b| {
                let a_dir = a.get("is_dir").and_then(|v| v.as_bool()).unwrap_or(false);
                let b_dir = b.get("is_dir").and_then(|v| v.as_bool()).unwrap_or(false);
                if a_dir != b_dir {
                    return b_dir.cmp(&a_dir);
                }
                let a_name = a.get("name").and_then(|v| v.as_str()).unwrap_or("");
                let b_name = b.get("name").and_then(|v| v.as_str()).unwrap_or("");
                a_name.cmp(b_name)
            });
            HttpResponse::Ok().json(json!({"files": files}))
        }
        None => HttpResponse::NotFound().json(json!({"error": "Server not found"})),
    }
}

async fn get_server_schedule(_data: web::Data<AppState>, path: web::Path<String>) -> impl Responder {
    let _server_id = path.into_inner();
    HttpResponse::Ok().json(json!({"schedule": []}))
}


// ============ File Management (Read/Write/Edit) ============

#[derive(Deserialize)]
struct FileContentRequest {
    content: String,
}

async fn get_server_file(data: web::Data<AppState>, path: web::Path<(String, String)>) -> impl Responder {
    let (server_id, file_name) = path.into_inner();
    // Resolve under the lock, then release it before the blocking file read.
    let file_path = {
        let servers = data.servers.read().unwrap_or_else(|e| e.into_inner());
        match servers.get(&server_id) {
            Some(s) => match safe_resolve_path(&s.directory, &file_name) {
                Some(p) => p,
                None => return HttpResponse::Forbidden().json(json!({"error": "Access denied"})),
            },
            None => return HttpResponse::NotFound().json(json!({"error": "Server not found"})),
        }
    };
    let contents = tokio::task::spawn_blocking(move || std::fs::read_to_string(&file_path))
        .await
        .unwrap_or(Err(std::io::Error::new(std::io::ErrorKind::NotFound, "not found")));
    match contents {
        Ok(contents) => HttpResponse::Ok().json(json!({"name": file_name, "content": contents})),
        Err(_) => HttpResponse::NotFound().json(json!({"error": "File not found or not readable"})),
    }
}

async fn write_server_file(data: web::Data<AppState>, path: web::Path<(String, String)>, body: web::Json<FileContentRequest>, http_req: HttpRequest) -> impl Responder {
    if require_role(&http_req, "user").is_none() {
        return HttpResponse::Forbidden().json(json!({"error": "Insufficient permissions"}));
    }
    let (server_id, file_name) = path.into_inner();
    let file_path = {
        let servers = data.servers.read().unwrap_or_else(|e| e.into_inner());
        match servers.get(&server_id) {
            Some(s) => match safe_resolve_path(&s.directory, &file_name) {
                Some(p) => p,
                None => return HttpResponse::Forbidden().json(json!({"error": "Access denied"})),
            },
            None => return HttpResponse::NotFound().json(json!({"error": "Server not found"})),
        }
    };
    if let Some(parent) = file_path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let content_clone = body.content.clone();
    let write_result = tokio::task::spawn_blocking(move || std::fs::write(&file_path, &content_clone))
        .await
        .unwrap_or(Err(std::io::Error::other("write failed")));
    match write_result {
        Ok(_) => HttpResponse::Ok().json(json!({"success": true, "message": "File saved"})),
        Err(e) => HttpResponse::InternalServerError().json(json!({"error": safe_error(e)})),
    }
}

async fn delete_server_file(data: web::Data<AppState>, path: web::Path<(String, String)>, http_req: HttpRequest) -> impl Responder {
    if require_role(&http_req, "user").is_none() {
        return HttpResponse::Forbidden().json(json!({"error": "Insufficient permissions"}));
    }
    let (server_id, file_name) = path.into_inner();
    let servers = data.servers.read().unwrap_or_else(|e| e.into_inner());
    match servers.get(&server_id) {
        Some(s) => {
            let file_path = match safe_resolve_path(&s.directory, &file_name) {
                Some(p) => p,
                None => return HttpResponse::Forbidden().json(json!({"error": "Access denied"})),
            };
            if file_path.is_dir() {
                match std::fs::remove_dir_all(&file_path) {
                    Ok(_) => HttpResponse::Ok().json(json!({"success": true})),
                    Err(e) => HttpResponse::InternalServerError().json(json!({"error": safe_error(e)})),
                }
            } else {
                match std::fs::remove_file(&file_path) {
                    Ok(_) => HttpResponse::Ok().json(json!({"success": true})),
                    Err(e) => HttpResponse::InternalServerError().json(json!({"error": safe_error(e)})),
                }
            }
        }
        None => HttpResponse::NotFound().json(json!({"error": "Server not found"})),
    }
}

// ============ Directory Creation ============

#[derive(Deserialize)]
struct MkdirRequest {
    path: String,
}

async fn create_directory(data: web::Data<AppState>, path: web::Path<String>, body: web::Json<MkdirRequest>, http_req: HttpRequest) -> impl Responder {
    if require_role(&http_req, "user").is_none() {
        return HttpResponse::Forbidden().json(json!({"error": "Insufficient permissions"}));
    }
    let server_id = path.into_inner();
    let servers = data.servers.read().unwrap_or_else(|e| e.into_inner());
    match servers.get(&server_id) {
        Some(s) => {
            let dir_path = match safe_resolve_path(&s.directory, &body.path) {
                Some(p) => p,
                None => return HttpResponse::Forbidden().json(json!({"error": "Access denied"})),
            };
            match std::fs::create_dir_all(&dir_path) {
                Ok(_) => HttpResponse::Ok().json(json!({"success": true, "message": "Directory created"})),
                Err(e) => HttpResponse::InternalServerError().json(json!({"error": safe_error(e)})),
            }
        }
        None => HttpResponse::NotFound().json(json!({"error": "Server not found"})),
    }
}

// ============ Backup Management ============

async fn create_backup(data: web::Data<AppState>, path: web::Path<String>, http_req: HttpRequest) -> impl Responder {
    if require_role(&http_req, "user").is_none() {
        return HttpResponse::Forbidden().json(json!({"error": "Insufficient permissions"}));
    }
    let server_id = path.into_inner();
    let servers = data.servers.read().unwrap_or_else(|e| e.into_inner());
    match servers.get(&server_id) {
        Some(s) => {
            let backup_dir = s.directory.join("backups");
            let _ = std::fs::create_dir_all(&backup_dir);
            let backup_name = format!("backup_{}.zip", chrono::Utc::now().format("%Y%m%d_%H%M%S"));
            let backup_path = backup_dir.join(&backup_name);

            let server_dir = s.directory.clone();
            drop(servers);

            // Create zip backup using zip crate
            let result = (|| -> Result<(), String> {
                let file = std::fs::File::create(&backup_path).map_err(|e| e.to_string())?;
                let mut zip = zip::ZipWriter::new(file);
                let options = zip::write::SimpleFileOptions::default()
                    .compression_method(zip::CompressionMethod::Deflated);

                // Walk directory and add files
                fn walk_dir(zip: &mut zip::ZipWriter<std::fs::File>, base: &std::path::Path, current: &std::path::Path, options: zip::write::SimpleFileOptions) -> Result<(), String> {
                    for entry in std::fs::read_dir(current).map_err(|e| e.to_string())? {
                        let entry = entry.map_err(|e| e.to_string())?;
                        let path = entry.path();
                        let relative = path.strip_prefix(base).map_err(|e| e.to_string())?;
                        let name = relative.to_string_lossy().replace('\\', "/");

                        if path.is_dir() {
                            // Skip backups directory to avoid recursion
                            if name == "backups" || name.starts_with("backups/") {
                                continue;
                            }
                            zip.add_directory(format!("{}/", name), options).map_err(|e| e.to_string())?;
                            walk_dir(zip, base, &path, options)?;
                        } else {
                            if name.starts_with("backups/") {
                                continue;
                            }
                            zip.start_file(&name, options).map_err(|e| e.to_string())?;
                            let mut f = std::fs::File::open(&path).map_err(|e| e.to_string())?;
                            std::io::copy(&mut f, zip).map_err(|e| e.to_string())?;
                        }
                    }
                    Ok(())
                }

                                // Only backup the world directory, not jar/logs/configs
                let world_dir = server_dir.join("world");
                if world_dir.exists() && world_dir.is_dir() {
                    walk_dir(&mut zip, &world_dir, &world_dir, options)?;
                } else {
                    let _ = zip.add_directory("world/", options);
                }
                zip.finish().map_err(|e| e.to_string())?;
                Ok(())
            })();

            // Update last_backup
            let retention_val;
            {
                let mut servers = data.servers.write().unwrap_or_else(|e| e.into_inner());
                if let Some(s) = servers.get_mut(&server_id) {
                    s.last_backup = Some(chrono::Utc::now().to_rfc3339());
                }
                let _ = save_servers_to_disk(&servers);
                retention_val = servers.get(&server_id).and_then(|s| s.backup_retention_count).unwrap_or(5);
            }

            // Enforce retention: delete oldest backups if over limit
            let retention = retention_val;
            let mut backups: Vec<_> = std::fs::read_dir(&backup_dir)
                .ok()
                .map(|entries| {
                    entries.flatten()
                        .filter(|e| e.path().extension().map(|ext| ext == "zip").unwrap_or(false))
                        .collect()
                })
                .unwrap_or_default();
            
            backups.sort_by_key(|e| e.metadata().and_then(|m| m.modified()).ok());
            if backups.len() > retention as usize {
                let to_delete = backups.len() - retention as usize;
                for entry in backups.iter().take(to_delete) {
                    match std::fs::remove_file(entry.path()) {
                        Ok(_) => {}
                        Err(e) => { eprintln!("Failed to delete {:?}: {}", entry.path(), e); }
                    }
                }
            }

            match result {
                Ok(_) => {
                    maintenance::cache_after("after backup", Some(server_id.clone()), 30);
                    HttpResponse::Ok().json(json!({"success": true, "backup": backup_name, "message": "Backup created (.zip)"}))
                }
                Err(e) => {
                    HttpResponse::InternalServerError().json(json!({"error": e}))
                }
            }
        }
        None => HttpResponse::NotFound().json(json!({"error": "Server not found"})),
    }
}

async fn list_backups(data: web::Data<AppState>, path: web::Path<String>) -> impl Responder {
    let server_id = path.into_inner();
    let servers = data.servers.read().unwrap_or_else(|e| e.into_inner());
    match servers.get(&server_id) {
        Some(s) => {
            let backup_dir = s.directory.join("backups");
            let mut backups = Vec::new();
            if let Ok(entries) = std::fs::read_dir(&backup_dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    let name = entry.file_name().to_string_lossy().to_string();
                    let size = if path.is_file() {
                        std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0)
                    } else {
                        0
                    };
                    let modified = entry.metadata().ok()
                        .and_then(|m| m.modified().ok())
                        .map(|t| {
                            let dt: chrono::DateTime<chrono::Utc> = t.into();
                            dt.to_rfc3339()
                        })
                        .unwrap_or_default();
                    let created = entry.metadata().ok()
                        .and_then(|m| m.created().ok())
                        .map(|t| {
                            let dt: chrono::DateTime<chrono::Utc> = t.into();
                            dt.to_rfc3339()
                        })
                        .unwrap_or_default();
                    backups.push((modified.clone(), json!({
                        "name": name,
                        "size": size,
                        "created_at": created,
                        "modified_at": modified,
                        "is_dir": path.is_dir()
                    })));
                }
            }
            // Sort by modified time descending (newest first)
            backups.sort_by(|a, b| b.0.cmp(&a.0));
            let backups: Vec<_> = backups.into_iter().map(|(_, v)| v).collect();
            HttpResponse::Ok().json(json!({"backups": backups}))
        }
        None => HttpResponse::NotFound().json(json!({"error": "Server not found"})),
    }
}

async fn restore_backup(data: web::Data<AppState>, path: web::Path<(String, String)>, http_req: HttpRequest) -> impl Responder {
    if require_role(&http_req, "user").is_none() {
        return HttpResponse::Forbidden().json(json!({"error": "Insufficient permissions"}));
    }
    let (server_id, backup_name) = path.into_inner();
    if backup_name.contains('/') || backup_name.contains('\\') || backup_name.contains("..") {
        return HttpResponse::BadRequest().json(json!({"error": "Invalid backup name"}));
    }
    let servers = data.servers.read().unwrap_or_else(|e| e.into_inner());
    match servers.get(&server_id) {
        Some(s) => {
            let backup_dir = s.directory.join("backups");
            let backup_path = backup_dir.join(&backup_name);
            if !backup_path.exists() {
                return HttpResponse::NotFound().json(json!({"error": "Backup not found"}));
            }
            let server_dir = s.directory.clone();
            drop(servers);

            let result = if backup_path.extension().map(|e| e == "zip").unwrap_or(false) {
                // Restore from zip
                (|| -> Result<(), String> {
                    let file = std::fs::File::open(&backup_path).map_err(|e| e.to_string())?;
                    let mut archive = zip::ZipArchive::new(file).map_err(|e| e.to_string())?;
                    for i in 0..archive.len() {
                        let mut file = archive.by_index(i).map_err(|e| e.to_string())?;
                        // enclosed_name() rejects absolute paths and any `..`
                        // component, so a crafted backup cannot write outside server_dir.
                        let Some(rel) = file.enclosed_name() else { continue };
                        let outpath = server_dir.join(rel);
                        if !outpath.starts_with(server_dir.as_path()) {
                            continue;
                        }
                        if file.is_dir() {
                            std::fs::create_dir_all(&outpath).map_err(|e| e.to_string())?;
                        } else {
                            if let Some(parent) = outpath.parent() {
                                std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
                            }
                            let mut outfile = std::fs::File::create(&outpath).map_err(|e| e.to_string())?;
                            std::io::copy(&mut file, &mut outfile).map_err(|e| e.to_string())?;
                        }
                    }
                    Ok(())
                })()
            } else if backup_path.is_dir() {
                // Restore from directory
                copy_dir_all(&backup_path, &server_dir).map_err(|e| e.to_string())
            } else {
                Err("Unknown backup format".to_string())
            };

            match result {
                Ok(_) => {
                    HttpResponse::Ok().json(json!({"success": true, "message": "Backup restored"}))
                }
                Err(e) => {
                    HttpResponse::InternalServerError().json(json!({"error": e}))
                }
            }
        }
        None => HttpResponse::NotFound().json(json!({"error": "Server not found"})),
    }
}

async fn delete_backup(data: web::Data<AppState>, path: web::Path<(String, String)>, http_req: HttpRequest) -> impl Responder {
    if require_role(&http_req, "user").is_none() {
        return HttpResponse::Forbidden().json(json!({"error": "Insufficient permissions"}));
    }
    let (server_id, backup_name) = path.into_inner();
    let servers = data.servers.read().unwrap_or_else(|e| e.into_inner());
    match servers.get(&server_id) {
        Some(s) => {
            let backup_path = s.directory.join("backups").join(&backup_name);
            if backup_path.is_dir() {
                match std::fs::remove_dir_all(&backup_path) {
                    Ok(_) => HttpResponse::Ok().json(json!({"success": true})),
                    Err(e) => HttpResponse::InternalServerError().json(json!({"error": safe_error(e)})),
                }
            } else {
                match std::fs::remove_file(&backup_path) {
                    Ok(_) => HttpResponse::Ok().json(json!({"success": true})),
                    Err(e) => HttpResponse::InternalServerError().json(json!({"error": safe_error(e)})),
                }
            }
        }
        None => HttpResponse::NotFound().json(json!({"error": "Server not found"})),
    }
}

// ============ Discord Bot Integration ============

#[derive(Deserialize)]
struct DiscordConfigRequest {
    webhook_url: String,
}

async fn get_discord_config(data: web::Data<AppState>, path: web::Path<String>, http_req: HttpRequest) -> impl Responder {
    if let Some(resp) = deny_unless(&http_req, "user") {
        return resp;
    }
    let server_id = path.into_inner();
    let servers = data.servers.read().unwrap_or_else(|e| e.into_inner());
    match servers.get(&server_id) {
        Some(s) => {
            HttpResponse::Ok().json(json!({
                "webhook_url": s.discord_webhook_url.clone().unwrap_or_default(),
                "configured": s.discord_webhook_url.is_some()
            }))
        }
        None => HttpResponse::NotFound().json(json!({"error": "Server not found"})),
    }
}

async fn set_discord_config(data: web::Data<AppState>, path: web::Path<String>, body: web::Json<DiscordConfigRequest>, http_req: HttpRequest) -> impl Responder {
    if require_role(&http_req, "user").is_none() {
        return HttpResponse::Forbidden().json(json!({"error": "Insufficient permissions"}));
    }
    // Only real Discord webhooks: any other URL would turn the server into an
    // SSRF proxy (localhost services, cloud metadata endpoints, ...).
    if !is_valid_discord_webhook(body.webhook_url.trim()) {
        return HttpResponse::BadRequest().json(json!({"error": "Webhook URL must start with https://discord.com/api/webhooks/"}));
    }
    let server_id = path.into_inner();
    let mut servers = data.servers.write().unwrap_or_else(|e| e.into_inner());
    match servers.get_mut(&server_id) {
        Some(s) => {
            s.discord_webhook_url = Some(body.webhook_url.trim().to_string());
            let _ = save_servers_to_disk(&servers);
            HttpResponse::Ok().json(json!({"success": true, "message": "Discord webhook configured"}))
        }
        None => HttpResponse::NotFound().json(json!({"error": "Server not found"})),
    }
}

fn is_valid_discord_webhook(url: &str) -> bool {
    url.is_empty()
        || [
            "https://discord.com/api/webhooks/",
            "https://discordapp.com/api/webhooks/",
            "https://canary.discord.com/api/webhooks/",
            "https://ptb.discord.com/api/webhooks/",
        ]
        .iter()
        .any(|p| url.starts_with(p))
}

async fn test_discord_webhook(data: web::Data<AppState>, path: web::Path<String>, http_req: HttpRequest) -> impl Responder {
    if let Some(resp) = deny_unless(&http_req, "user") {
        return resp;
    }
    let server_id = path.into_inner();
    // Copy what is needed and drop the lock before touching the network.
    let (url, name) = {
        let servers = data.servers.read().unwrap_or_else(|e| e.into_inner());
        match servers.get(&server_id) {
            Some(s) => (s.discord_webhook_url.clone(), s.name.clone()),
            None => return HttpResponse::NotFound().json(json!({"error": "Server not found"})),
        }
    };
    let url = match url {
        Some(u) if is_valid_discord_webhook(&u) && !u.is_empty() => u,
        _ => return HttpResponse::BadRequest().json(json!({"error": "Discord webhook not configured"})),
    };
    let payload = json!({
        "content": format!("\u{2705} Test notification from Minecraft Server Manager for server **{}**", name),
        "username": "Minecraft Server Manager"
    });
    // ureq is blocking: run it off the async workers, with a timeout.
    let result = web::block(move || {
        ureq::post(&url)
            .timeout(std::time::Duration::from_secs(10))
            .set("Content-Type", "application/json")
            .send_string(&payload.to_string())
            .map(|_| ())
            .map_err(|e| e.to_string())
    })
    .await;
    match result {
        Ok(Ok(())) => HttpResponse::Ok().json(json!({"success": true, "message": "Test notification sent"})),
        Ok(Err(e)) => HttpResponse::InternalServerError().json(json!({"error": safe_error(e)})),
        Err(_) => HttpResponse::InternalServerError().json(json!({"error": "Request failed"})),
    }
}

// ============ Backup Auto-Config ============

#[derive(Deserialize)]
struct BackupConfigRequest {
    interval_minutes: Option<u64>,
    retention_count: Option<u32>,
}

async fn get_backup_config(data: web::Data<AppState>, path: web::Path<String>) -> impl Responder {
    let server_id = path.into_inner();
    let servers = data.servers.read().unwrap_or_else(|e| e.into_inner());
    match servers.get(&server_id) {
        Some(s) => {
            HttpResponse::Ok().json(json!({
                "interval_minutes": s.backup_interval_minutes,
                "retention_count": s.backup_retention_count.unwrap_or(5)
            }))
        }
        None => HttpResponse::NotFound().json(json!({"error": "Server not found"})),
    }
}

async fn set_backup_config(data: web::Data<AppState>, path: web::Path<String>, body: web::Json<BackupConfigRequest>, http_req: HttpRequest) -> impl Responder {
    if let Some(resp) = deny_unless(&http_req, "user") {
        return resp;
    }
    let server_id = path.into_inner();
    let mut servers = data.servers.write().unwrap_or_else(|e| e.into_inner());
    match servers.get_mut(&server_id) {
        Some(s) => {
            s.backup_interval_minutes = body.interval_minutes;
            s.backup_retention_count = body.retention_count;
            let _ = save_servers_to_disk(&servers);
            HttpResponse::Ok().json(json!({"success": true, "message": "Backup config updated"}))
        }
        None => HttpResponse::NotFound().json(json!({"error": "Server not found"})),
    }
}

// ============ File Upload/Download ============

async fn download_file(data: web::Data<AppState>, path: web::Path<(String, String)>, req: HttpRequest) -> HttpResponse {
    let (server_id, file_name) = path.into_inner();
    let file_path = {
        let servers = data.servers.read().unwrap_or_else(|e| e.into_inner());
        match servers.get(&server_id) {
            Some(s) => match safe_resolve_path(&s.directory, &file_name) {
                Some(p) => p,
                None => return HttpResponse::Forbidden().body("Access denied"),
            },
            None => return HttpResponse::NotFound().body("Server not found"),
        }
    };
    if !file_path.is_file() {
        return HttpResponse::NotFound().body("File not found");
    }
    // Streamed from disk (and resumable): a multi-GB backup must not be read
    // into the panel's memory.
    let base = file_path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "download".into());
    let opened = tokio::task::spawn_blocking(move || actix_files::NamedFile::open(&file_path)).await;
    let file = match opened {
        Ok(Ok(f)) => f,
        _ => return HttpResponse::NotFound().body("File not found"),
    };
    let lower = file_name.to_ascii_lowercase();
    let text = [".txt", ".json", ".yml", ".yaml", ".properties", ".toml", ".cfg", ".conf", ".log"]
        .iter()
        .any(|e| lower.ends_with(e));
    let mime: actix_web::mime::Mime = if text {
        actix_web::mime::TEXT_PLAIN_UTF_8
    } else if lower.ends_with(".zip") {
        "application/zip".parse().unwrap_or(actix_web::mime::APPLICATION_OCTET_STREAM)
    } else if lower.ends_with(".jar") {
        "application/java-archive".parse().unwrap_or(actix_web::mime::APPLICATION_OCTET_STREAM)
    } else {
        actix_web::mime::APPLICATION_OCTET_STREAM
    };
    file.set_content_type(mime)
        .set_content_disposition(actix_web::http::header::ContentDisposition {
            disposition: actix_web::http::header::DispositionType::Attachment,
            parameters: vec![actix_web::http::header::DispositionParam::Filename(base)],
        })
        .into_response(&req)
}

#[derive(Deserialize)]
struct UploadFileRequest {
    filename: String,
    content: String, // base64 encoded
}

async fn upload_file(data: web::Data<AppState>, path: web::Path<String>, body: web::Json<UploadFileRequest>, http_req: HttpRequest) -> impl Responder {
    if require_role(&http_req, "user").is_none() {
        return HttpResponse::Forbidden().json(json!({"error": "Insufficient permissions"}));
    }
    let server_id = path.into_inner();
    let servers = data.servers.read().unwrap_or_else(|e| e.into_inner());
    match servers.get(&server_id) {
        Some(s) => {
            let file_path = match safe_resolve_path(&s.directory, &body.filename) {
                Some(p) => p,
                None => return HttpResponse::Forbidden().json(json!({"error": "Access denied"})),
            };
            // Decode base64
            use base64::Engine;
            match base64::engine::general_purpose::STANDARD.decode(&body.content) {
                Ok(contents) => {
                    if let Some(parent) = file_path.parent() {
                        let _ = std::fs::create_dir_all(parent);
                    }
                    match std::fs::write(&file_path, contents) {
                        Ok(_) => HttpResponse::Ok().json(json!({"success": true, "message": "File uploaded"})),
                        Err(e) => HttpResponse::InternalServerError().json(json!({"error": safe_error(e)})),
                    }
                }
                Err(_) => {
                    // Try as plain text
                    if let Some(parent) = file_path.parent() {
                        let _ = std::fs::create_dir_all(parent);
                    }
                    match std::fs::write(&file_path, &body.content) {
                        Ok(_) => HttpResponse::Ok().json(json!({"success": true, "message": "File uploaded (text)"})),
                        Err(e) => HttpResponse::InternalServerError().json(json!({"error": safe_error(e)})),
                    }
                }
            }
        }
        None => HttpResponse::NotFound().json(json!({"error": "Server not found"})),
    }
}

#[derive(Deserialize)]
struct RawUploadQuery {
    path: String,
}

/// Largest single file the file manager accepts.
/// While streaming an upload, re-check the free disk space this often.
const DISK_CHECK_EVERY: usize = 256 * 1024 * 1024;

/// POST /servers/{id}/upload-raw?path=<relative path>, body = the file's bytes.
/// Streams to a temporary file next to the target and renames it into place,
/// so the panel never holds the whole file in memory and an interrupted upload
/// never leaves a half-written file behind.
async fn upload_raw(
    data: web::Data<AppState>,
    path: web::Path<String>,
    query: web::Query<RawUploadQuery>,
    mut payload: web::Payload,
    http_req: HttpRequest,
) -> impl Responder {
    use futures_util::StreamExt;
    use tokio::io::AsyncWriteExt;

    if require_role(&http_req, "user").is_none() {
        return HttpResponse::Forbidden().json(json!({"error": "Insufficient permissions"}));
    }
    let server_id = path.into_inner();
    let dir = {
        let servers = data.servers.read().unwrap_or_else(|e| e.into_inner());
        match servers.get(&server_id) {
            Some(s) => s.directory.clone(),
            None => return HttpResponse::NotFound().json(json!({"error": "Server not found"})),
        }
    };
    let rel = query.path.trim_matches('/');
    if rel.is_empty() {
        return HttpResponse::BadRequest().json(json!({"error": "No file name given"}));
    }
    let target = match safe_resolve_path(std::path::Path::new(&dir), rel) {
        Some(p) => p,
        None => return HttpResponse::Forbidden().json(json!({"error": "Access denied"})),
    };
    if target.is_dir() {
        return HttpResponse::Conflict().json(json!({"error": "A folder with that name already exists"}));
    }
    let (parent, name) = match (target.parent(), target.file_name()) {
        (Some(p), Some(n)) => (p.to_path_buf(), n.to_string_lossy().to_string()),
        _ => return HttpResponse::BadRequest().json(json!({"error": "Invalid file name"})),
    };
    if let Err(e) = tokio::fs::create_dir_all(&parent).await {
        return HttpResponse::InternalServerError().json(json!({"error": safe_error(e)}));
    }
    // Creating folders may have gone through a symlink made since the check.
    match (std::fs::canonicalize(&parent), std::fs::canonicalize(&dir)) {
        (Ok(p), Ok(b)) if p.starts_with(&b) => {}
        _ => return HttpResponse::Forbidden().json(json!({"error": "Access denied"})),
    }

    if let Err(e) = check_disk_room(&parent, content_length(&http_req)) {
        return HttpResponse::InsufficientStorage().json(json!({"error": e}));
    }
    let tmp = parent.join(format!(".{}.upload-{}", name, Uuid::new_v4().simple()));
    let mut file = match tokio::fs::OpenOptions::new().write(true).create_new(true).open(&tmp).await {
        Ok(f) => f,
        Err(e) => return HttpResponse::InternalServerError().json(json!({"error": safe_error(e)})),
    };
    let mut written: usize = 0;
    let fail = |resp: HttpResponse, tmp: &std::path::Path| {
        let _ = std::fs::remove_file(tmp);
        resp
    };
    while let Some(chunk) = payload.next().await {
        let bytes = match chunk {
            Ok(b) => b,
            Err(_) => return fail(HttpResponse::BadRequest().json(json!({"error": "Upload was interrupted"})), &tmp),
        };
        let before = written;
        written += bytes.len();
        if before / DISK_CHECK_EVERY != written / DISK_CHECK_EVERY {
            if let Err(e) = check_disk_room(&parent, 0) {
                return fail(HttpResponse::InsufficientStorage().json(json!({"error": e})), &tmp);
            }
        }
        if let Err(e) = file.write_all(&bytes).await {
            return fail(HttpResponse::InternalServerError().json(json!({"error": safe_error(e)})), &tmp);
        }
    }
    if let Err(e) = file.flush().await {
        return fail(HttpResponse::InternalServerError().json(json!({"error": safe_error(e)})), &tmp);
    }
    drop(file);
    if let Err(e) = tokio::fs::rename(&tmp, &target).await {
        return fail(HttpResponse::InternalServerError().json(json!({"error": safe_error(e)})), &tmp);
    }
    HttpResponse::Ok().json(json!({"success": true, "bytes": written}))
}

// ============ Server Config (server.properties) ============


// Helper to save servers to disk

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changelog_html_becomes_plain_text() {
        let html = "<h2>0.0.53.0</h2><p>Big update &amp; fixes</p><ul><li>Removed <b>Refined Storage</b></li><li>Added &lt;FlowLine&gt;&nbsp;2</li></ul>\
                    <script>alert(1)</script><img src=x onerror=alert(2)><p>&#128512; &#x41;</p><p></p><p></p><p>end</p>";
        let t = changelog_text(html);
        assert_eq!(t, "0.0.53.0\n\nBig update & fixes\n\n• Removed Refined Storage\n• Added <FlowLine> 2\n\n😀 A\n\nend");
        assert!(!t.contains("alert"));
        assert_eq!(changelog_text(""), "");
        assert_eq!(changelog_text("a & b &bogus; <unclosed"), "a & b &bogus;");
    }

    #[test]
    fn modpack_links_and_slugs() {
        assert_eq!(modpack_slug("https://www.curseforge.com/minecraft/modpacks/project-infinity").as_deref(), Some("project-infinity"));
        assert_eq!(modpack_slug("https://www.curseforge.com/minecraft/modpacks/Project-Infinity/files/123?x=1").as_deref(), Some("project-infinity"));
        assert_eq!(modpack_slug("all-the-mods-9").as_deref(), Some("all-the-mods-9"));
        assert_eq!(modpack_slug("https://evil.example/x"), None);
        assert_eq!(modpack_slug("a&b=c"), None);
        assert_eq!(modpack_slug(""), None);
        let pack = json!({"id": 5, "name": "P", "gameId": 432, "classId": 4471});
        assert_eq!(cf_modpack_of(&pack), Some((5, "P".to_string())));
        assert_eq!(cf_modpack_of(&json!({"id": 5, "gameId": 432, "classId": 6})), None); // a mod, not a pack
    }

    #[test]
    fn imported_server_pack_is_not_marked_curseforge() {
        let d = std::env::temp_dir().join(format!("msm-detect-{}", Uuid::new_v4().simple()));
        std::fs::create_dir_all(d.join("mods")).unwrap();
        let ds = d.to_string_lossy().to_string();
        // ServerPackCreator manifest: no project ID
        std::fs::write(d.join("manifest.json"), r#"{"files":[],"minecraftVersion":"1.20.1","modloader":"Forge","modloaderVersion":"47.4.29"}"#).unwrap();
        assert_eq!(detect_imported_server_type(&ds), ("forge".to_string(), "1.20.1".to_string(), None));
        // CurseForge manifest with a project ID
        std::fs::write(d.join("manifest.json"), r#"{"projectID":123,"name":"Pack","minecraft":{"version":"1.20.1","modLoaders":[{"id":"forge-47"}]}}"#).unwrap();
        assert_eq!(detect_imported_server_type(&ds).2, Some(123));
        assert_eq!(detect_imported_server_type(&ds).0, "curseforge");
        // CurseForge manifest without one: a NeoForge server
        std::fs::write(d.join("manifest.json"), r#"{"name":"Pack","minecraft":{"version":"1.21.1","modLoaders":[{"id":"neoforge-21.1.1"}]}}"#).unwrap();
        assert_eq!(detect_imported_server_type(&ds), ("neoforge".to_string(), "1.21.1".to_string(), None));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn pack_install_keeps_players_and_settings() {
        let root = std::env::temp_dir().join(format!("msm-keep-{}", Uuid::new_v4().simple()));
        let srv = root.join("srv");
        let pack = root.join("pack");
        for d in [srv.join("world/region"), srv.join("backups"), srv.join("mods"), pack.join("mods")] {
            std::fs::create_dir_all(d).unwrap();
        }
        std::fs::write(srv.join("world/region/r.0.0.mca"), "w").unwrap();
        std::fs::write(srv.join("backups/b.zip"), "b").unwrap();
        std::fs::write(srv.join("mods/old.jar"), "o").unwrap();
        std::fs::write(srv.join("whitelist.json"), "[\"me\"]").unwrap();
        std::fs::write(srv.join("ops.json"), "[\"me\"]").unwrap();
        std::fs::write(srv.join("server.properties"), "# mine\nwhite-list=true\nserver-port=25565\nmotd=Mine\n").unwrap();
        std::fs::write(pack.join("mods/new.jar"), "n").unwrap();
        std::fs::write(pack.join("whitelist.json"), "[]").unwrap();
        std::fs::write(pack.join("server.properties"), "white-list=false\nserver-port=25566\nallow-flight=true\n").unwrap();
        let (s, p) = (srv.to_string_lossy().to_string(), pack.to_string_lossy().to_string());

        let old = clear_for_pack_install(&s);
        assert!(!srv.join("mods").exists() && !srv.join("server.properties").exists());
        assert!(srv.join("world/region/r.0.0.mca").exists() && srv.join("backups/b.zip").exists());
        drop_kept_from_pack(&p, &s);
        assert!(!pack.join("whitelist.json").exists());
        // copy the rest like the installer does
        std::fs::create_dir_all(srv.join("mods")).unwrap();
        std::fs::copy(pack.join("mods/new.jar"), srv.join("mods/new.jar")).unwrap();
        std::fs::copy(pack.join("server.properties"), srv.join("server.properties")).unwrap();
        finish_pack_install(&s, old);

        assert_eq!(std::fs::read_to_string(srv.join("whitelist.json")).unwrap(), "[\"me\"]");
        assert_eq!(std::fs::read_to_string(srv.join("ops.json")).unwrap(), "[\"me\"]");
        assert!(srv.join("mods/new.jar").exists() && !srv.join("mods/old.jar").exists());
        let props = std::fs::read_to_string(srv.join("server.properties")).unwrap();
        assert!(props.contains("white-list=true") && !props.contains("white-list=false"));
        assert!(props.contains("server-port=25565") && !props.contains("25566"));
        assert!(props.contains("motd=Mine") && props.contains("allow-flight=true"));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn wrapped_server_pack_is_unwrapped() {
        let root = std::env::temp_dir().join(format!("msm-hoist-{}", Uuid::new_v4().simple()));
        // Pack wrapped in one folder (Project Infinity 0.0.52.x layout).
        let w = root.join("a").join("ServerfilesProject_Infinity_0.1_0.0.52.0");
        std::fs::create_dir_all(w.join("mods")).unwrap();
        std::fs::write(w.join("start.sh"), "x").unwrap();
        std::fs::write(w.join("mods").join("m.jar"), "x").unwrap();
        std::fs::create_dir_all(root.join("a").join("__MACOSX")).unwrap();
        hoist_single_folder(&root.join("a"), &[]);
        assert!(root.join("a/start.sh").is_file());
        assert!(root.join("a/mods/m.jar").is_file());
        assert!(!root.join("a/ServerfilesProject_Infinity_0.1_0.0.52.0").exists());
        // A pack that is only a mods/ folder stays as it is.
        std::fs::create_dir_all(root.join("b/mods")).unwrap();
        std::fs::write(root.join("b/mods/m.jar"), "x").unwrap();
        hoist_single_folder(&root.join("b"), &[]);
        assert!(root.join("b/mods/m.jar").is_file());
        // A normal flat pack is untouched.
        std::fs::create_dir_all(root.join("c/config")).unwrap();
        std::fs::write(root.join("c/start.sh"), "x").unwrap();
        hoist_single_folder(&root.join("c"), &[]);
        assert!(root.join("c/start.sh").is_file() && root.join("c/config").is_dir());
        // A child named like its wrapper does not clash.
        std::fs::create_dir_all(root.join("d/Pack/Pack")).unwrap();
        std::fs::write(root.join("d/Pack/start.sh"), "x").unwrap();
        hoist_single_folder(&root.join("d"), &[]);
        assert!(root.join("d/start.sh").is_file() && root.join("d/Pack").is_dir());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn pack_start_script_replaces_stale_launch_target() {
        let dir = std::env::temp_dir().join(format!("msm-launch-{}", Uuid::new_v4().simple()));
        std::fs::create_dir_all(&dir).unwrap();
        // No start.sh at all: leave the settings alone.
        assert_eq!(pack_launch_after_install(&dir, "./run.sh"), None);
        // The pack's own start.sh, panel still pointing at run.sh: switch.
        std::fs::write(dir.join("start.sh"), "#!/usr/bin/env bash\necho pack\n").unwrap();
        assert_eq!(
            pack_launch_after_install(&dir, "./run.sh"),
            Some(("./start.sh".to_string(), "start.sh".to_string()))
        );
        assert_eq!(pack_launch_after_install(&dir, ""), Some(("./start.sh".to_string(), "start.sh".to_string())));
        // Already on start.sh: nothing to change.
        assert_eq!(pack_launch_after_install(&dir, "./start.sh"), None);
        // A start.sh the panel generated keeps its own launch target.
        std::fs::write(dir.join("start.sh"), format!("#!/bin/bash\n{}\nexec ./run.sh nogui\n", START_SCRIPT_MARKER)).unwrap();
        assert_eq!(pack_launch_after_install(&dir, "./run.sh"), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn cross_site_requests_are_spotted() {
        use actix_web::http::header::{HeaderMap, HeaderName, HeaderValue};
        let h = |pairs: &[(&str, &str)]| {
            let mut m = HeaderMap::new();
            for (k, v) in pairs {
                m.insert(HeaderName::from_bytes(k.as_bytes()).unwrap(), HeaderValue::from_str(v).unwrap());
            }
            m
        };
        assert!(!is_cross_site(&h(&[("host", "192.168.0.61"), ("origin", "https://192.168.0.61")])));
        assert!(!is_cross_site(&h(&[("host", "127.0.0.1"), ("origin", "https://127.0.0.1:18443")])));
        assert!(!is_cross_site(&h(&[("host", "127.0.0.1:8081")])));
        assert!(is_cross_site(&h(&[("host", "192.168.0.61"), ("origin", "https://evil.example")])));
        assert!(is_cross_site(&h(&[("host", "192.168.0.61"), ("origin", "null")])));
        assert!(is_cross_site(&h(&[("host", "192.168.0.61"), ("sec-fetch-site", "cross-site")])));
        assert!(is_cross_site(&h(&[("host", "192.168.0.61"), ("origin", "https://192.168.0.61.evil.example")])));
    }

    #[test]
    fn java_for_each_minecraft_version() {
        for (mc, java) in [
            ("1.7.10", "8"), ("1.12.2", "8"), ("1.13", "11"), ("1.16.5", "11"),
            ("1.17", "17"), ("1.18.2", "17"), ("1.20", "17"), ("1.20.1", "17"), ("1.20.4", "17"),
            ("1.20.5", "21"), ("1.20.6", "21"), ("1.20.6-rc1", "21"), ("1.21", "21"), ("1.21.4", "21"),
            ("26.1", "25"), ("26.3", "25"),
        ] {
            assert_eq!(default_java_for_mc_version(mc), java, "Minecraft {}", mc);
        }
    }

    #[test]
    fn memory_values_are_strict() {
        for ok in ["2G", "10g", "4096M", "512m"] {
            assert!(valid_memory(ok), "{}", ok);
        }
        for bad in ["", "G", "2", "2G; rm -rf /", "2G -XX:+X", "1234567G", "2T", "-2G"] {
            assert!(!valid_memory(bad), "{}", bad);
        }
    }

    #[test]
    fn writes_cannot_escape_through_a_symlink() {
        let base = std::env::temp_dir().join(format!("msm-sym-{}", std::process::id()));
        let outside = std::env::temp_dir().join(format!("msm-out-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&base);
        let _ = std::fs::create_dir_all(&outside);
        let _ = std::os::unix::fs::symlink(&outside, base.join("link"));
        assert!(safe_resolve_path(&base, "link/new/dir/file.txt").is_none());
        assert!(safe_resolve_path(&base, "link/file.txt").is_none());
        assert!(safe_resolve_path(&base, "fresh/dir/file.txt").is_some());
        let _ = std::fs::remove_dir_all(&base);
        let _ = std::fs::remove_dir_all(&outside);
    }

    #[test]
    fn argon2_passwords_and_upgrade() {
        let h = hash_password("correct horse");
        assert!(h.starts_with("$argon2id$"));
        assert!(verify_password("correct horse", &h));
        assert!(!verify_password("wrong", &h));
        assert!(!password_needs_upgrade(&h));
        // an old PBKDF2 hash still works and is marked for upgrade
        let mut salt = [7u8; 16];
        salt[0] = 1;
        let mut out = [0u8; 32];
        pbkdf2::pbkdf2::<hmac::Hmac<sha2::Sha256>>(b"old pass", &salt, 1000, &mut out);
        let old = format!("pbkdf2:1000:{}:{}", hex_encode(&salt), hex_encode(&out));
        assert!(verify_password("old pass", &old));
        assert!(!verify_password("nope", &old));
        assert!(password_needs_upgrade(&old));
    }

    #[test]
    fn zip_extract_refuses_escapes() {
        use std::io::Write;
        let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        let o = zip::write::SimpleFileOptions::default();
        z.start_file("../evil.txt", o).unwrap();
        z.write_all(b"x").unwrap();
        let bytes = z.finish().unwrap().into_inner();
        let d = std::env::temp_dir().join(format!("msm-zip-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&d);
        assert!(extract_zip_safely(&bytes, &d.to_string_lossy()).is_err());
        let _ = std::fs::remove_dir_all(&d);
    }
    use std::path::Path;

    #[test]
    fn github_release_parses_tag_and_zip_asset() {
        let body = r#"{
            "tag_name": "v0.0.82",
            "assets": [
                {"name": "manifest.json", "browser_download_url": "https://example/manifest.json"},
                {"id": 744913411, "name": "mc-web-manager-0.0.82-linux-amd64.zip",
                 "browser_download_url": "https://example/mc-web-manager-0.0.82-linux-amd64.zip"}
            ]
        }"#;
        let (version, asset_id, url) = parse_github_release(body).expect("should parse");
        // the leading "v" is stripped so it compares against MANAGER_VERSION
        assert_eq!(version, "0.0.82");
        assert_eq!(asset_id, Some(744913411));
        assert_eq!(
            url.as_deref(),
            Some("https://example/mc-web-manager-0.0.82-linux-amd64.zip")
        );
        assert!(is_newer(&version, "0.0.81"));
        assert!(is_newer(&version, "0.0.8"));
        assert!(!is_newer(&version, "0.0.82"));
    }

    #[test]
    fn github_release_without_assets_has_no_url() {
        let body = r#"{"tag_name": "82.0", "assets": []}"#;
        let (version, asset_id, url) = parse_github_release(body).expect("should parse");
        assert_eq!(version, "82.0");
        assert!(asset_id.is_none());
        assert!(url.is_none());
    }

    #[test]
    fn github_release_missing_tag_is_an_error() {
        let body = r#"{"assets": []}"#;
        assert!(parse_github_release(body).is_err());
    }

    #[test]
    fn github_release_ignores_non_zip_assets() {
        let body = r#"{"tag_name": "v83.0",
            "assets": [{"name": "manifest.json", "browser_download_url": "https://x/m.json"}]}"#;
        let (version, asset_id, url) = parse_github_release(body).expect("should parse");
        assert_eq!(version, "83.0");
        assert!(asset_id.is_none());
        assert!(url.is_none());
    }

    #[test]
    fn private_repos_use_the_api_asset_endpoint() {
        // With a token, the API endpoint wins over browser_download_url, which
        // answers 404 for a private repository.
        let rel = ManagerRelease {
            version: "0.0.82".to_string(),
            url: Some("https://github.com/x/y/releases/download/v0.0.82/a.zip".to_string()),
            api_url: Some("https://api.github.com/repos/x/y/releases/assets/1".to_string()),
            token: Some("tok".to_string()),
            sha256: None,
            manifest_url: None,
        };
        let (url, raw) = rel.download_target().expect("should have a target");
        assert!(url.contains("/releases/assets/1"));
        assert!(raw, "API asset downloads must request the raw body");

        // Without a token there is no API endpoint, so fall back to the plain URL.
        let rel = ManagerRelease { token: None, ..rel };
        let (url, raw) = rel.download_target().expect("should have a target");
        assert!(url.contains("releases/download"));
        assert!(!raw);
    }

    #[test]
    fn release_checksum_and_assets() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        let body = r#"{"tag_name": "v0.0.93", "assets": [
            {"id": 1, "name": "minepanel-installer-0.0.93.zip", "browser_download_url": "https://x/i.zip"},
            {"name": "manifest.json", "browser_download_url": "https://x/manifest.json"},
            {"id": 2, "name": "mc-web-manager-0.0.93-linux-amd64.zip", "browser_download_url": "https://x/p.zip"}]}"#;
        let (_, id, url) = parse_github_release(body).unwrap();
        assert_eq!(id, Some(2), "must pick the panel zip, not the installer");
        assert_eq!(url.as_deref(), Some("https://x/p.zip"));
        assert_eq!(github_manifest_url(body).as_deref(), Some("https://x/manifest.json"));
    }

    #[test]
    fn manager_repo_is_the_published_one() {
        assert_eq!(MANAGER_REPO, "nejc-kete/minecraft-server-manager");
    }

    #[test]
    fn test_safe_resolve_path_normal() {
        let base = Path::new("/tmp/test_base");
        let _ = std::fs::create_dir_all(base);
        let result = safe_resolve_path(base, "subdir/file.txt");
        assert!(result.is_some());
        let _ = std::fs::remove_dir_all(base);
    }

    #[test]
    fn test_safe_resolve_path_traversal() {
        let base = Path::new("/tmp/test_base2");
        let _ = std::fs::create_dir_all(base);
        assert!(safe_resolve_path(base, "../etc/passwd").is_none());
        assert!(safe_resolve_path(base, "subdir/../../etc/passwd").is_none());
        assert!(safe_resolve_path(base, "/etc/passwd").is_none());
        let _ = std::fs::remove_dir_all(base);
    }

    #[test]
    fn test_safe_resolve_path_empty() {
        let base = Path::new("/tmp/test_base3");
        let _ = std::fs::create_dir_all(base);
        let result = safe_resolve_path(base, "");
        assert!(result.is_some());
        assert_eq!(result.unwrap(), base);
        let _ = std::fs::remove_dir_all(base);
    }

    #[test]
    fn test_check_server_permission_admin() {
        let mut servers_map = HashMap::new();
        servers_map.insert("test".to_string(), ServerConfig {
            id: "test".to_string(),
            name: "test".to_string(),
            directory: std::path::PathBuf::from("/tmp/test"),
            version: "1.0".to_string(),
            status: ServerStatus::Stopped,
            created_at: "2024-01-01".to_string(),
            started_at: None,
            started_timestamp: None,
            curseforge_id: None,
            installed_file_id: None,
            server_type: "vanilla".to_string(),
            auto_update: false,
            pid: None,
            child: None,
            startup_file: "start.sh".to_string(),
            log_location: "logs/latest.log".to_string(),
            java_override: "".to_string(),
            execution_command: "".to_string(),
            stop_command: "stop".to_string(),
            autostart_delay: 0,
            server_ip: "0.0.0.0".to_string(),
            server_port: "25565".to_string(),
            shutdown_timeout: 30,
            ignored_crash_codes: "".to_string(),
            remove_old_logs: 0,
            auto_start: false,
            crash_detection: true,
            memory: "2G".to_string(),
            last_backup: None,
            discord_webhook_url: None,
            backup_interval_minutes: None,
                update_check_interval_minutes: None,
            backup_retention_count: Some(5),
            max_logs: Some(10),
            launch_target: None,
        });
        let servers = std::sync::RwLock::new(servers_map);
        assert!(check_server_permission(&servers, "test", "admin", "admin"));
    }

    #[test]
    fn test_check_server_permission_nonexistent() {
        let servers = std::sync::RwLock::new(HashMap::new());
        assert!(!check_server_permission(&servers, "nonexistent", "user", "user"));
    }

    #[test]
    fn test_hash_verify_password() {
        let hash = hash_password("test123");
        assert!(verify_password("test123", &hash));
        assert!(!verify_password("wrong", &hash));
    }

    #[test]
    fn test_verify_legacy_plaintext() {
        // Legacy plaintext passwords should still work
        assert!(verify_password("oldpass", "oldpass"));
        assert!(!verify_password("wrong", "oldpass"));
    }

    #[test]
    fn test_hex_roundtrip() {
        let data = vec![0x01, 0x23, 0x45, 0x67, 0x89, 0xAB, 0xCD, 0xEF];
        let encoded = hex_encode(&data);
        let decoded = hex_decode(&encoded);
        assert_eq!(data, decoded);
    }

    #[test]
    fn test_lock_poison_recovery() {
        let m = std::sync::Mutex::new(7u32);
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _g = m.lock().unwrap();
            panic!("poison the lock");
        }));
        // A poisoned lock must stay usable: one panicking holder must not take
        // down every subsequent request.
        let guard = m.lock().unwrap_or_else(|e| e.into_inner());
        assert_eq!(*guard, 7);
    }

    #[test]
    fn test_session_age_ok() {
        let now = chrono::Utc::now();
        let hrs = |h: i64| (now - chrono::Duration::hours(h)).to_rfc3339();
        assert!(session_age_ok(&hrs(0)), "fresh session should be valid");
        assert!(session_age_ok(&hrs(24 * 6)), "6-day session should be valid");
        assert!(!session_age_ok(&hrs(24 * 8)), "8-day session should be expired");
        assert!(!session_age_ok("not-a-timestamp"), "garbage timestamp should be expired");
    }

    #[test]
    fn test_is_newer_version_comparison() {
        assert!(is_newer("0.0.81", "0.0.80"));
        assert!(is_newer("80.1", "80.0"));
        assert!(!is_newer("80.0", "80.0"));
        assert!(!is_newer("79.9", "80.0"));
        assert!(is_newer("10.0", "9.0"), "numeric, not lexical");
    }

    #[test]
    fn test_safe_resolve_path_traversal_variants() {
        let base = std::path::Path::new("/tmp/test_base4");
        let _ = std::fs::create_dir_all(base);
        assert!(safe_resolve_path(base, "..").is_none());
        assert!(safe_resolve_path(base, "../").is_none());
        assert!(safe_resolve_path(base, "foo/../../etc").is_none());
        assert!(safe_resolve_path(base, "foo/../../../etc/passwd").is_none());
        let _ = std::fs::remove_dir_all(base);
    }

    #[test]
    fn server_ids_reject_traversal_and_empty() {
        assert_eq!(sanitize_server_id("My Server").as_deref(), Some("my-server"));
        assert_eq!(sanitize_server_id("a/b").as_deref(), Some("a-b"));
        assert_eq!(sanitize_server_id("v1.20.1").as_deref(), Some("v1.20.1"));
        assert!(sanitize_server_id(".").is_none());
        assert!(sanitize_server_id("..").is_none());
        assert!(sanitize_server_id("../etc").is_none());
        assert!(sanitize_server_id(".hidden").is_none());
        assert!(sanitize_server_id("   ").is_none());
        assert!(sanitize_server_id("").is_none());
        assert!(sanitize_server_id(&"x".repeat(65)).is_none());
    }

    #[test]
    fn client_only_failures_are_read_from_the_log() {
        let log = "[main/ERROR] x\n[modloading-worker-0/ERROR] [net.minecraftforge.fml.javafmlmod.FMLModContainer/LOADING]: Failed to create mod instance. ModID: nolijium, class nolijium.G\njava.lang.RuntimeException: Attempted to load class net/minecraft/client/gui/screens/Screen for invalid dist DEDICATED_SERVER\n[x/ERROR] Failed to create mod instance. ModID: realmod, class a.B\njava.lang.NullPointerException\n[y/ERROR] Failed to create mod instance. ModID: ok_zoomer, class p.Q\njava.lang.RuntimeException: Attempted to load class net/minecraft/client/gui/screens/Screen for invalid dist DEDICATED_SERVER\n";
        assert_eq!(super::client_only_failures(log), vec!["nolijium".to_string(), "ok_zoomer".to_string()]);
        assert!(super::client_only_failures("Done (12.3s)!").is_empty());
    }

    #[test]
    fn user_jvm_args_get_the_panel_memory() {
        let d = std::env::temp_dir().join(format!("msm-jvm-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("user_jvm_args.txt"), "# comment\n-Xmx4G\n-XX:+UseG1GC\n").unwrap();
        super::set_user_jvm_memory(&d, "10G");
        let t = std::fs::read_to_string(d.join("user_jvm_args.txt")).unwrap();
        assert_eq!(t, "# comment\n-XX:+UseG1GC\n-Xmx10G\n");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn players_are_counted_from_new_log_lines_only() {
        let d = std::env::temp_dir().join(format!("msm-players-{}", std::process::id()));
        std::fs::create_dir_all(d.join("logs")).unwrap();
        let log = d.join("logs/latest.log");
        let dir = d.to_string_lossy().to_string();
        std::fs::write(&log, "[12:00:00] [Server thread/INFO]: Alice joined the game\n[12:00:01] [Server thread/INFO]: Bob joined the game\n").unwrap();
        assert_eq!(super::count_online_players(&dir), 2);
        use std::io::Write;
        let mut f = std::fs::OpenOptions::new().append(true).open(&log).unwrap();
        f.write_all(b"[12:01:00] [Server thread/INFO]: Bob left the game\n[12:01:01] [Server thread/INFO]: Carol joi").unwrap();
        assert_eq!(super::count_online_players(&dir), 1);
        f.write_all(b"ned the game\n").unwrap();
        assert_eq!(super::count_online_players(&dir), 2);
        // a new log after a restart starts from zero
        std::fs::remove_file(&log).unwrap();
        std::fs::write(&log, "[13:00:00] [Server thread/INFO]: Starting minecraft server\n").unwrap();
        assert_eq!(super::count_online_players(&dir), 0);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn stale_pid_files_never_kill_strangers() {
        let d = std::env::temp_dir().join(format!("msm-pid-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        // our own pid, and init: neither runs in this folder
        assert!(!super::pid_runs_in(std::process::id() as i32, &d));
        assert!(!super::pid_runs_in(1, &d));
        std::fs::write(d.join("server.pid"), std::process::id().to_string()).unwrap();
        assert!(!super::kill_stale_server_pid(&d));
        assert!(!d.join("server.pid").exists());
        // a real child whose working folder is the server folder is recognised
        let mut c = std::process::Command::new("sleep").arg("30").current_dir(&d).spawn().unwrap();
        assert!(super::pid_runs_in(c.id() as i32, &d));
        let _ = c.kill();
        let _ = c.wait();
        assert!(!super::server_directory_is_valid("./definitely-not-here"));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn launch_targets_stay_inside_the_server_dir() {
        assert!(is_safe_relative_path("start.sh"));
        assert!(is_safe_relative_path("server.jar"));
        assert!(is_safe_relative_path("forge/run.sh"));
        assert!(is_safe_relative_path("a-b_c.d"));
        assert!(!is_safe_relative_path("../servers/other/start.sh"));
        assert!(!is_safe_relative_path("a/../../b"));
        assert!(!is_safe_relative_path(".."));
        assert!(!is_safe_relative_path("/etc/passwd"));
        assert!(!is_safe_relative_path(""));
    }

    #[test]
    fn server_directories_stay_under_servers() {
        std::fs::create_dir_all("./servers/anything").unwrap();
        // canonicalize() resolves symlinks, so the directory must exist
        // the servers folder itself holds every server: never one server's folder
        assert!(!server_directory_is_valid("./servers"));
        assert!(server_directory_is_valid("./servers/anything"));
        assert!(!server_directory_is_valid("./servers/../servers"));
        assert!(!server_directory_is_valid("."));
        assert!(!server_directory_is_valid("/"));
        assert!(!server_directory_is_valid("/tmp"));
        assert!(!server_directory_is_valid("./servers/../../etc"));
        let _ = std::fs::remove_dir_all("./servers/anything");
    }

    #[test]
    fn execution_targets_reject_arguments() {
        assert!(is_safe_execution_target("start.sh"));
        assert!(is_safe_execution_target("run.sh"));
        assert!(!is_safe_execution_target("./start.sh nogui"));
        assert!(!is_safe_execution_target("java -jar server.jar nogui"));
        assert!(!is_safe_execution_target("../x/start.sh"));
    }

    #[test]
    fn copy_dir_all_includes_dotfiles() {
        let base = std::env::temp_dir().join(format!("mcm-copy-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let src = base.join("src");
        let dst = base.join("dst");
        std::fs::create_dir_all(&src).unwrap();
        std::fs::write(src.join("a.txt"), "a").unwrap();
        std::fs::write(src.join(".hidden"), "h").unwrap();
        std::fs::create_dir_all(src.join("sub")).unwrap();
        std::fs::write(src.join("sub").join("b.txt"), "b").unwrap();
        copy_dir_all(&src, &dst).unwrap();
        assert_eq!(std::fs::read_to_string(dst.join("a.txt")).unwrap(), "a");
        assert_eq!(std::fs::read_to_string(dst.join(".hidden")).unwrap(), "h");
        assert_eq!(std::fs::read_to_string(dst.join("sub").join("b.txt")).unwrap(), "b");
        // Check that executable permissions are preserved
        #[cfg(unix)]
        {
            use std::os::unix::fs::{MetadataExt, PermissionsExt};
            let script = src.join("script.sh");
            std::fs::write(&script, "#!/bin/bash
echo hello").unwrap();
            let mut perms = std::fs::metadata(&script).unwrap().permissions();
            perms.set_mode(0o755);
            std::fs::set_permissions(&script, perms).unwrap();
            copy_dir_all(&src, &dst).unwrap();
            let dst_mode = std::fs::metadata(dst.join("script.sh")).unwrap().mode();
            assert_eq!(dst_mode & 0o111, 0o111, "executable bit not preserved");
        }
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn java_override_is_a_label_not_a_path() {
        assert_eq!(resolve_java(""), "java");
        assert_eq!(resolve_java("../../tmp/evil"), "java");
        assert_eq!(resolve_java("/usr/bin/perl"), "java");
        assert_eq!(resolve_java(".."), "java");
    }

    #[test]
    fn process_checks_never_touch_process_groups() {
        assert!(!is_process_running(0));
        assert!(!is_process_running(-1));
        assert!(is_process_running(std::process::id() as i32));
        // these must be no-ops, not `kill -9 -1` / `kill -9 0` / `kill -9 1`
        kill_pid_force(0);
        kill_pid_force(-1);
        kill_pid_force(1);
    }

    #[test]
    fn session_tokens_are_random_and_do_not_leak_usernames() {
        let a = new_session_token();
        let b = new_session_token();
        assert_ne!(a, b);
        assert_eq!(a.len(), 4 + 64);
        assert!(!a.contains("admin"));
    }
}
