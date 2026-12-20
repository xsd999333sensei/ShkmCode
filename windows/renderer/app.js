(() => {
  'use strict';

  const $ = (sel, root = document) => root.querySelector(sel);
  const $$ = (sel, root = document) => Array.from(root.querySelectorAll(sel));
  const api = window.shkm;

  function genSessionId() {
    return 'shkm-' + Date.now().toString(36) + '-' + Math.random().toString(36).slice(2, 8);
  }

  const state = {
    workspace: localStorage.getItem('shkm.workspace') || '',
    theme: localStorage.getItem('shkm.theme.v2') || 'light',
    tab: 'chat',
    mainTab: 'chat',
    rightTab: 'files',
    rightOpen: true,
    sessionId: localStorage.getItem('shkm.session') || genSessionId(),
    sessionTitle: '',
    sessions: (() => { try { const a = JSON.parse(localStorage.getItem('shkm.sessions') || '[]'); return Array.isArray(a) ? a : []; } catch { return []; } })(),
    commands: [],
    loadingHistory: false,
    searchQuery: '',
    piConnected: false,
    piStarting: false,
    busy: false,
    cmdId: 0,
    stream: null,
    toolCards: new Map(),
    fileRel: '',
    editingFile: null,
    previewing: false,
    activeShellId: null,
    termStreams: new Map(),
    models: [],
    thinkingLevels: [],
    currentModel: null,
    currentThinking: '',
    recent: (() => { try { return JSON.parse(localStorage.getItem('shkm.recent') || '[]'); } catch { return []; } })()
  };

  const els = {};
  const TAB_TITLES = { chat: '对话', files: '文件', terminal: '终端', settings: '设置' };

  function cacheEls() {
    els.messages = $('#messages');
    els.input = $('#input');
    els.sendBtn = $('#sendBtn');
    els.stopBtn = $('#stopBtn');
    els.busyHint = $('#busyHint');
    els.workspacePath = $('#workspacePath');
    els.piStatusText = $('#piStatusText');
    els.piDot = $('#piDot');
    els.modelInfo = $('#modelInfo');
    els.tabTitle = $('#tabTitle');
    els.filePath = $('#filePath');
    els.fileList = $('#fileList');
    els.fileEditor = $('#fileEditor');
    els.editorName = $('#editorName');
    els.fileContent = $('#fileContent');
    els.filePreview = $('#filePreview');
    els.togglePreview = $('#togglePreview');
    els.termCwd = $('#termCwd');
    els.termOut = $('#termOut');
    els.termInput = $('#termInput');
    els.toast = $('#toast');
    els.modelChip = $('#modelChip');
    els.modelInfo = $('#modelInfo');
    els.thinkingChip = $('#thinkingChip');
    els.thinkingInfo = $('#thinkingInfo');
    els.modelMenu = $('#modelMenu');
    els.thinkingMenu = $('#thinkingMenu');
    els.recentWorkspaces = $('#recentWorkspaces');
    els.titlebarStatus = $('#titlebarStatus');
    els.sidebar = $('#sidebar');
    els.titlePiStatus = $('#titlePiStatus');
    els.titlePiDot = $('#titlePiDot');
    els.tabTitle = $('#tabTitle');
    els.taskSubtitle = $('#taskSubtitle');
    els.sessionList = $('#sessionList');
    els.searchWrap = $('#searchWrap');
    els.searchInput = $('#searchInput');
    els.pluginList = $('#pluginList');
    els.pluginCount = $('#pluginCount');
    els.rightPane = $('#rightPane');
    els.toggleRightPane = $('#toggleRightPane');
    els.captionModel = $('#captionModel');
    els.projectName = $('#projectName');
  }

  function toast(message, ms = 3200) {
    if (!els.toast) return;
    els.toast.textContent = message;
    els.toast.classList.remove('hidden');
    clearTimeout(toast._timer);
    toast._timer = setTimeout(() => els.toast.classList.add('hidden'), ms);
  }

  function scrollBottom() {
    if (els.messages) els.messages.scrollTop = els.messages.scrollHeight;
  }

  // ── Markdown 渲染（轻量、安全转义） ─────────────────────────────────────
  function escapeHtml(text) {
    return String(text)
      .replace(/&/g, '&amp;')
      .replace(/</g, '&lt;')
      .replace(/>/g, '&gt;')
      .replace(/"/g, '&quot;')
      .replace(/'/g, '&#39;');
  }

  function renderInline(escaped) {
    let out = escaped;
    out = out.replace(/`([^`]+)`/g, '<code>$1</code>');
    out = out.replace(/\*\*([^*]+)\*\*/g, '<strong>$1</strong>');
    out = out.replace(/\[([^\]]+)\]\((https?:\/\/[^)\s]+)\)/g, '<a data-href="$2">$1</a>');
    return out;
  }

  function renderMarkdown(raw) {
    const source = String(raw || '').replace(/\r\n/g, '\n');
    const lines = source.split('\n');
    let html = '';
    let i = 0;
    while (i < lines.length) {
      const line = lines[i];
      if (/^\s*```/.test(line)) {
        const lang = line.replace(/^\s*```/, '').trim();
        i++;
        const buf = [];
        while (i < lines.length && !/^\s*```\s*$/.test(lines[i])) { buf.push(lines[i]); i++; }
        if (i < lines.length) i++;
        const codeEsc = escapeHtml(buf.join('\n'));
        html += `<div class="code-block"><div class="code-head"><span>${escapeHtml(lang || 'code')}</span><button data-copy="${encodeURIComponent(buf.join('\n'))}">复制</button></div><pre><code>${codeEsc}</code></pre></div>`;
        continue;
      }
      if (/^\s*$/.test(line)) { i++; continue; }
      const heading = line.match(/^(#{1,4})\s+(.*)$/);
      if (heading) {
        const level = Math.min(heading[1].length, 3);
        html += `<h${level}>${renderInline(escapeHtml(heading[2]))}</h${level}>`;
        i++; continue;
      }
      if (/^\s*[-*]\s+/.test(line)) {
        html += '<ul>';
        while (i < lines.length && /^\s*[-*]\s+/.test(lines[i])) {
          html += `<li>${renderInline(escapeHtml(lines[i].replace(/^\s*[-*]\s+/, '')))}</li>`;
          i++;
        }
        html += '</ul>';
        continue;
      }
      if (/^\s*>\s?/.test(line)) {
        const buf = [];
        while (i < lines.length && /^\s*>\s?/.test(lines[i])) { buf.push(lines[i].replace(/^\s*>\s?/, '')); i++; }
        html += `<blockquote>${renderInline(escapeHtml(buf.join('\n')).replace(/\n/g, '<br>'))}</blockquote>`;
        continue;
      }
      if (/^\s*(-{3,}|\*{3,})\s*$/.test(line)) { html += '<hr>'; i++; continue; }
      const buf = [line];
      i++;
      while (i < lines.length && !/^\s*$/.test(lines[i]) && !/^\s*(```|#{1,4}\s|[-*]\s+|>)/.test(lines[i]) && !/^\s*(-{3,}|\*{3,})\s*$/.test(lines[i])) {
        buf.push(lines[i]); i++;
      }
      html += `<p>${renderInline(escapeHtml(buf.join('\n')).replace(/\n/g, '<br>'))}</p>`;
    }
    return html;
  }

  function extractResultText(value) {
    if (!value) return '';
    if (typeof value === 'string') return value;
    if (Array.isArray(value)) {
      return value.map((item) => {
        if (!item) return '';
        if (typeof item === 'string') return item;
        if (item.type === 'text' && typeof item.text === 'string') return item.text;
        if (item.type === 'image') return '[image]';
        return JSON.stringify(item).slice(0, 2000);
      }).join('\n');
    }
    if (typeof value === 'object') {
      if (value.content) return extractResultText(value.content);
      if (typeof value.text === 'string') return value.text;
      try { return JSON.stringify(value, null, 2).slice(0, 12000); } catch { return String(value); }
    }
    return String(value);
  }

  // ── 主题 ──────────────────────────────────────────────────────────────
  function resolvedTheme() {
    if (state.theme === 'light') return 'light';
    if (state.theme === 'dark') return 'dark';
    return window.matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light';
  }

  function applyTheme() {
    const resolved = resolvedTheme();
    document.documentElement.setAttribute('data-theme', resolved);
    const label = state.theme === 'system' ? `跟随系统（${resolved === 'dark' ? 'Pi Dark' : 'MiMo 纸白'}）` : (resolved === 'dark' ? 'Pi Dark' : 'MiMo 纸白（默认）');
    const st = $('#setTheme');
    if (st) st.textContent = label;
    Starfield.refreshPalette();
  }

  function setTheme(theme) {
    state.theme = theme;
    localStorage.setItem('shkm.theme.v2', theme);
    applyTheme();
  }

  // ── 星空 + 流星背景（Pi 配色） ────────────────────────────────────────
  const Starfield = (() => {
    let canvas, ctx, w = 0, h = 0, stars = [], meteors = [], raf = null, startNs = 0, palette = {};
    const reduceMotion = window.matchMedia('(prefers-reduced-motion: reduce)').matches;

    function readPalette() {
      const css = getComputedStyle(document.documentElement);
      const v = (name) => css.getPropertyValue(name).trim();
      palette = {
        dark: document.documentElement.getAttribute('data-theme') === 'dark',
        violet: v('--violet') || '#C08BE8',
        blue: v('--blue') || '#8FA9EC',
        green: v('--green') || '#7CD8AC',
        text: v('--text') || '#E2E2E8'
      };
    }

    function build() {
      const area = w * h;
      const cores = navigator.hardwareConcurrency || 4;
      const mem = navigator.deviceMemory || 4;
      const low = cores <= 4 || mem <= 4;
      const starCount = low ? 52 : (area < 900000 ? 90 : 140);
      const meteorCount = low ? 2 : (area < 900000 ? 3 : 5);
      stars = Array.from({ length: starCount }, () => ({
        x: Math.random(), y: Math.random(),
        r: Math.random() < 0.15 ? 1.1 + Math.random() * 0.8 : 0.5 + Math.random() * 0.7,
        phase: Math.random() * Math.PI * 2,
        speed: 0.5 + Math.random() * 1.8,
        base: Math.random() < 0.15 ? 0.7 + Math.random() * 0.25 : 0.25 + Math.random() * 0.45
      }));
      meteors = Array.from({ length: meteorCount }, (_, i) => ({
        period: 5.5 + i * 2.1 + Math.random() * 2,
        offset: i * 1.8 + Math.random() * 2,
        sx: -0.1 + Math.random() * 0.85,
        sy: -0.15 + Math.random() * 0.5,
        angle: (24 + Math.random() * 28) * Math.PI / 180,
        dur: 0.9 + Math.random() * 0.6
      }));
    }

    function resize() {
      canvas = canvas || $('#backdrop');
      if (!canvas) return;
      const dpr = window.devicePixelRatio || 1;
      w = window.innerWidth; h = window.innerHeight;
      canvas.width = Math.round(w * dpr);
      canvas.height = Math.round(h * dpr);
      ctx = canvas.getContext('2d');
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      build();
      if (reduceMotion) drawStatic();
    }

    function hexToRgb(hex) {
      const m = /^#?([a-f\d]{2})([a-f\d]{2})([a-f\d]{2})$/i.exec(hex.trim());
      return m ? [parseInt(m[1], 16), parseInt(m[2], 16), parseInt(m[3], 16)] : [255, 255, 255];
    }
    const rgba = (hex, a) => { const [r, g, b] = hexToRgb(hex); return `rgba(${r},${g},${b},${a})`; };

    function drawStatic() {
      if (!ctx) return;
      ctx.clearRect(0, 0, w, h);
      for (const s of stars) {
        ctx.beginPath();
        ctx.arc(s.x * w, s.y * h, s.r, 0, Math.PI * 2);
        ctx.fillStyle = rgba(palette.dark ? '#FFFFFF' : palette.violet, s.base * (palette.dark ? 0.8 : 0.35));
        ctx.fill();
      }
    }

    function draw(t) {
      if (!ctx || !ctx.canvas) return;
      ctx.clearRect(0, 0, w, h);
      if (palette.dark) {
        const g1 = ctx.createRadialGradient(w * 0.12, h * 0.12, 0, w * 0.12, h * 0.12, w * 0.55);
        g1.addColorStop(0, rgba(palette.violet, 0.10)); g1.addColorStop(1, 'rgba(0,0,0,0)');
        ctx.fillStyle = g1; ctx.fillRect(0, 0, w, h);
        const g2 = ctx.createRadialGradient(w * 0.9, h * 0.85, 0, w * 0.9, h * 0.85, w * 0.6);
        g2.addColorStop(0, rgba(palette.blue, 0.08)); g2.addColorStop(1, 'rgba(0,0,0,0)');
        ctx.fillStyle = g2; ctx.fillRect(0, 0, w, h);
      } else {
        const g1 = ctx.createRadialGradient(w * 0.1, h * 0.1, 0, w * 0.1, h * 0.1, w * 0.55);
        g1.addColorStop(0, rgba(palette.violet, 0.05)); g1.addColorStop(1, 'rgba(0,0,0,0)');
        ctx.fillStyle = g1; ctx.fillRect(0, 0, w, h);
      }
      for (const s of stars) {
        const tw = 0.55 + 0.45 * Math.sin(t * s.speed + s.phase);
        const alpha = Math.min(1, s.base * tw * (palette.dark ? 0.95 : 0.32));
        ctx.beginPath();
        ctx.arc(s.x * w, s.y * h, s.r, 0, Math.PI * 2);
        ctx.fillStyle = rgba(palette.dark ? '#FFFFFF' : palette.violet, alpha);
        ctx.fill();
      }
      for (const m of meteors) {
        const cycle = (((t + m.offset) % m.period) + m.period) % m.period;
        const u = cycle / m.dur;
        if (u > 1) continue;
        const fade = Math.sin(u * Math.PI);
        if (fade <= 0.02) continue;
        const dirX = Math.cos(m.angle), dirY = Math.sin(m.angle);
        const travel = (w + h) * 0.85;
        const hx = m.sx * w + dirX * travel * u;
        const hy = m.sy * h + dirY * travel * u;
        const tailLen = w * 0.14;
        const tx = hx - dirX * tailLen, ty = hy - dirY * tailLen;
        const grad = ctx.createLinearGradient(tx, ty, hx, hy);
        grad.addColorStop(0, 'rgba(0,0,0,0)');
        grad.addColorStop(0.6, rgba(palette.violet, 0.45 * fade));
        grad.addColorStop(1, rgba(palette.dark ? '#FFFFFF' : palette.blue, 0.85 * fade));
        ctx.strokeStyle = grad;
        ctx.lineWidth = palette.dark ? 1.6 : 1.3;
        ctx.lineCap = 'round';
        ctx.beginPath(); ctx.moveTo(tx, ty); ctx.lineTo(hx, hy); ctx.stroke();
        ctx.beginPath();
        ctx.arc(hx, hy, 1.9, 0, Math.PI * 2);
        ctx.fillStyle = rgba('#FFFFFF', 0.85 * fade);
        ctx.fill();
      }
    }

    function loop(now) {
      if (!startNs) startNs = now;
      if (document.documentElement.getAttribute('data-theme') === 'dark') {
        draw((now - startNs) / 1000);
      }
      raf = requestAnimationFrame(loop);
    }

    function start() {
      resize();
      window.addEventListener('resize', resize);
      window.matchMedia('(prefers-color-scheme: dark)').addEventListener('change', () => { if (state.theme === 'system') applyTheme(); });
      if (!reduceMotion) raf = requestAnimationFrame(loop);
    }

    function refreshPalette() { readPalette(); if (reduceMotion) drawStatic(); }

    return { start, refreshPalette };
  })();

  // ── 状态显示 ──────────────────────────────────────────────────────────
  function setPiStatus(mode, text) {
    state.piConnected = mode === 'on' || mode === 'busy';
    const dotCls = 'dot' + (mode === 'on' ? ' on' : mode === 'busy' ? ' busy' : mode === 'err' ? ' err' : '');
    if (els.piStatusText) els.piStatusText.textContent = text;
    if (els.piDot) els.piDot.className = dotCls;
    if (els.titlePiDot) els.titlePiDot.className = dotCls;
    if (els.titlePiStatus) els.titlePiStatus.textContent = text || 'Pi';
    const conn = $('#setPiConn');
    if (conn) conn.textContent = mode === 'err' ? '未连接/错误' : (state.piConnected ? '已连接' : '连接中');
    if (els.titlebarStatus) {
      els.titlebarStatus.textContent = text ? `Pi · ${text}` : 'Pi';
    }
  }

  function setBusyUI() {
    if (els.stopBtn) els.stopBtn.classList.toggle('hidden', !state.busy);
    if (els.sendBtn) {
      els.sendBtn.textContent = state.busy ? '↪' : '↑';
      els.sendBtn.title = state.busy ? '追加指令（steer）' : '发送（Enter）';
      els.sendBtn.setAttribute('aria-label', state.busy ? '追加指令' : '发送');
    }
    if (els.busyHint) els.busyHint.textContent = state.busy ? 'Pi 正在工作…（可追加指令或停止）' : '';
    const dotCls = 'dot' + (state.busy ? ' busy' : (!state.piConnected ? ' err' : ' on'));
    if (els.piDot) els.piDot.className = dotCls;
    if (els.titlePiDot) els.titlePiDot.className = dotCls;
  }

  function ensureWelcome() {
    if (els.messages.children.length > 0) return;
    const w = document.createElement('div');
    w.className = 'welcome';
    w.innerHTML = `<div class="welcome-eyebrow">SHKMCODE · PI AGENT</div>
      <h1>今天想让 Pi 完成什么？</h1>
      <p class="welcome-sub">选择工作区后，给 Pi 一个目标：它可以检查文件、运行命令、编辑内容并完成多步骤任务。模型、工具与扩展均来自本机 Pi。</p>
      <div class="suggest-list">
        <button class="suggest-card" data-prompt="请浏览当前工作区，概述项目结构、技术栈和关键入口文件。"><span class="suggest-ico">⌕</span><span class="suggest-text"><strong>探索当前项目</strong><small>浏览目录结构，总结技术栈与关键入口</small></span><span class="suggest-arrow">↗</span></button>
        <button class="suggest-card" data-prompt="请检查当前项目，运行测试或构建，定位并修复发现的问题。"><span class="suggest-ico">⚙</span><span class="suggest-text"><strong>检查并修复问题</strong><small>运行测试或构建，定位错误并给出修复</small></span><span class="suggest-arrow">↗</span></button>
        <button class="suggest-card" data-prompt="请帮我实现一个新功能："><span class="suggest-ico">✦</span><span class="suggest-text"><strong>实现一个新功能</strong><small>描述需求，Pi 会读写文件并执行命令</small></span><span class="suggest-arrow">↗</span></button>
      </div>`;
    els.messages.append(w);
  }

  function clearTranscript() {
    els.messages.innerHTML = '';
    state.stream = null;
    state.toolCards.clear();
    ensureWelcome();
  }

  function addUserMessage(text) {
    const welcome = $('.welcome', els.messages);
    if (welcome) welcome.remove();
    const el = document.createElement('div');
    el.className = 'msg msg-user';
    el.textContent = text;
    els.messages.append(el);
    scrollBottom();
  }

  function addSystemMessage(text, cls = 'msg-system') {
    const welcome = $('.welcome', els.messages);
    if (welcome) welcome.remove();
    const el = document.createElement('div');
    el.className = 'msg ' + cls;
    el.textContent = text;
    els.messages.append(el);
    scrollBottom();
  }

  function createAssistantStream() {
    const wrap = document.createElement('div');
    wrap.className = 'msg msg-assistant';
    const content = document.createElement('div');
    content.className = 'content streaming-cursor';
    wrap.append(content);
    els.messages.append(wrap);
    state.stream = { wrap, content, text: '', thinking: '', thinkingEl: null, thinkingTextEl: null };
    scrollBottom();
  }

  function appendThinkingDelta(delta) {
    const s = state.stream;
    if (!s) return;
    if (!s.thinkingEl) {
      const d = document.createElement('details');
      d.className = 'thinking';
      d.open = true;
      d.innerHTML = '<summary>思考中…</summary><pre></pre>';
      s.wrap.insertBefore(d, s.content);
      s.thinkingEl = d;
      s.thinkingTextEl = $('pre', d);
    }
    s.thinking += delta;
    s.thinkingTextEl.textContent = s.thinking;
    scrollBottom();
  }

  function finalizeAssistantMessage(message) {
    const s = state.stream;
    if (!s) return;
    const blocks = Array.isArray(message && message.content) ? message.content : [];
    const thoughts = [];
    const texts = [];
    for (const b of blocks) {
      if (!b) continue;
      if (b.type === 'thinking' && !b.redacted && b.thinking) thoughts.push(b.thinking);
      else if (b.type === 'text' && b.text) texts.push(b.text);
    }
    if (thoughts.length && s.thinkingTextEl) {
      s.thinkingTextEl.textContent = thoughts.join('\n');
      const summary = $('summary', s.thinkingEl);
      if (summary) summary.textContent = '思考过程';
      s.thinkingEl.open = false;
    }
    const text = texts.length ? texts.join('') : (s.text || '');
    const contentEl = s.content;
    contentEl.classList.remove('streaming-cursor');
    contentEl.innerHTML = text ? renderMarkdown(text) : '';
    if (message && (message.stopReason === 'error' || message.stopReason === 'aborted')) {
      const err = document.createElement('div');
      err.className = 'msg-error';
      err.textContent = message.stopReason === 'aborted' ? '已中止' : (message.errorMessage || '模型请求失败');
      s.wrap.append(err);
    }
    if (!text && !thoughts.length && !(message && message.errorMessage)) {
      s.wrap.remove();
    }
    state.stream = null;
    scrollBottom();
  }

  function addToolCard(id, name, args) {
    const card = document.createElement('div');
    card.className = 'tool-card';
    let argsText = '';
    if (args) {
      if (typeof args === 'string') argsText = args;
      else { try { argsText = JSON.stringify(args, null, 2).slice(0, 1800); } catch { argsText = String(args); } }
    }
    card.innerHTML = `<div class="tool-head"><span>▸</span><span class="tool-name"></span><span class="tool-status">运行中…</span></div><div class="tool-args"></div><pre class="tool-out"></pre>`;
    $('.tool-name', card).textContent = name || 'tool';
    const argsEl = $('.tool-args', card);
    if (argsText) argsEl.textContent = argsText; else argsEl.remove();
    els.messages.append(card);
    state.toolCards.set(id, { card, out: $('.tool-out', card), status: $('.tool-status', card), output: '' });
    scrollBottom();
  }

  function updateToolCard(id, deltaText) {
    const entry = state.toolCards.get(id);
    if (!entry) return;
    entry.output = (entry.output + (deltaText || '')).slice(-40000);
    entry.out.textContent = entry.output.length > 12000 ? entry.output.slice(-12000) : entry.output;
    scrollBottom();
  }

  function finishToolCard(id, result, isError, durationMs) {
    const entry = state.toolCards.get(id);
    if (!entry) return;
    const text = extractResultText(result);
    entry.out.textContent = text.length > 16000 ? text.slice(0, 16000) + '\n…（已截断）' : text;
    if (!text) entry.out.textContent = '（无输出）';
    entry.status.textContent = isError ? '失败' : (durationMs != null ? `完成 · ${(durationMs / 1000).toFixed(2)}s` : '完成');
    if (isError) entry.card.classList.add('error');
    scrollBottom();
  }

  function modelLabel(m) {
    if (!m) return '选择模型';
    const name = m.name || m.id || m.modelId || '';
    const provider = m.provider || '';
    return provider ? `${provider}/${name}` : name;
  }

  function updateModelChips() {
    const label = modelLabel(state.currentModel);
    if (els.modelInfo) {
      els.modelInfo.textContent = label;
      els.modelInfo.title = label;
    }
    if (els.captionModel) {
      els.captionModel.textContent = state.currentModel ? label : 'Pi · ShkmCode';
      els.captionModel.title = label;
    }
    if (els.thinkingInfo) {
      const levels = state.thinkingLevels || [];
      const canThink = !levels.length || !(levels.length === 1 && levels[0] === 'off');
      els.thinkingInfo.textContent = canThink ? (state.currentThinking || 'medium') : 'off';
    }
  }

  function hideMenus() {
    if (els.modelMenu) els.modelMenu.classList.add('hidden');
    if (els.thinkingMenu) els.thinkingMenu.classList.add('hidden');
  }

  function toggleModelMenu() {
    if (!els.modelMenu) return;
    if (!els.modelMenu.classList.contains('hidden')) { hideMenus(); return; }
    hideMenus();
    els.modelMenu.innerHTML = '';
    const list = state.models || [];
    if (!list.length) {
      const empty = document.createElement('div');
      empty.className = 'menu-empty';
      empty.textContent = '未获取到可用模型（请检查 Pi 模型配置）';
      els.modelMenu.append(empty);
    } else {
      const current = state.currentModel || {};
      for (const m of list) {
        const item = document.createElement('div');
        item.className = 'menu-item' + ((current.provider === m.provider && (current.id || current.modelId) === (m.id || m.modelId)) ? ' active' : '');
        item.textContent = modelLabel(m);
        item.title = modelLabel(m);
        item.addEventListener('click', async () => {
          hideMenus();
          await api.pi.send({ id: nextId(), type: 'set_model', provider: m.provider, modelId: m.id || m.modelId });
          await api.pi.send({ id: nextId(), type: 'get_state' });
          await api.pi.send({ id: nextId(), type: 'get_available_thinking_levels' });
        });
        els.modelMenu.append(item);
      }
    }
    els.modelMenu.classList.remove('hidden');
  }

  function toggleThinkingMenu() {
    if (!els.thinkingMenu) return;
    if (!els.thinkingMenu.classList.contains('hidden')) { hideMenus(); return; }
    hideMenus();
    els.thinkingMenu.innerHTML = '';
    const levels = (state.thinkingLevels && state.thinkingLevels.length) ? state.thinkingLevels : ['off', 'minimal', 'low', 'medium', 'high', 'xhigh', 'max'];
    for (const level of levels) {
      const item = document.createElement('div');
      item.className = 'menu-item' + (level === state.currentThinking ? ' active' : '');
      item.textContent = level;
      item.addEventListener('click', async () => {
        hideMenus();
        state.currentThinking = level;
        updateModelChips();
        await api.pi.send({ id: nextId(), type: 'set_thinking_level', level });
      });
      els.thinkingMenu.append(item);
    }
    els.thinkingMenu.classList.remove('hidden');
  }

  function renderRecentWorkspaces() {
    if (!els.recentWorkspaces) return;
    els.recentWorkspaces.innerHTML = '';
    const items = (state.recent || []).slice(0, 5);
    for (const p of items) {
      if (!p || p === state.workspace) continue;
      const parts = p.split(/[\\/]/).filter(Boolean);
      const name = parts[parts.length - 1] || p;
      const el = document.createElement('div');
      el.className = 'recent-item';
      el.textContent = '↺ ' + name;
      el.title = p;
      el.addEventListener('click', () => applyWorkspace(p));
      els.recentWorkspaces.append(el);
    }
  }

  function rememberWorkspace(path) {
    if (!path) return;
    const list = [path, ...(state.recent || []).filter((p) => p !== path)].slice(0, 8);
    state.recent = list;
    localStorage.setItem('shkm.recent', JSON.stringify(list));
    renderRecentWorkspaces();
  }

  // ── 会话（Pi --session-id 持久化 + 侧栏最近任务） ─────────────────────
  function workspaceName(path) {
    if (!path) return '未选择项目';
    const parts = String(path).split(/[\\/]/).filter(Boolean);
    return parts[parts.length - 1] || path;
  }

  function loadSessions() {
    try {
      const arr = JSON.parse(localStorage.getItem('shkm.sessions') || '[]');
      state.sessions = Array.isArray(arr) ? arr.filter((s) => s && s.id) : [];
    } catch { state.sessions = []; }
    const current = state.sessions.find((s) => s.id === state.sessionId);
    state.sessionTitle = current ? (current.title || '新任务') : '';
  }

  function saveSessions() {
    state.sessions.sort((a, b) => (b.updated || 0) - (a.updated || 0));
    state.sessions = state.sessions.slice(0, 40);
    localStorage.setItem('shkm.sessions', JSON.stringify(state.sessions));
  }

  function currentSession() {
    return state.sessions.find((s) => s.id === state.sessionId);
  }

  function upsertSession() {
    if (!state.workspace) return;
    let entry = currentSession();
    if (!entry) {
      entry = { id: state.sessionId, title: state.sessionTitle || '新任务', updated: Date.now(), workspace: state.workspace };
      state.sessions.unshift(entry);
    } else {
      entry.title = state.sessionTitle || entry.title || '新任务';
      entry.updated = Date.now();
      entry.workspace = state.workspace;
    }
    saveSessions();
    renderSessions();
  }

  function updateTopbarTitle() {
    if (!els.tabTitle) return;
    if (state.mainTab === 'plugins') els.tabTitle.textContent = '插件与扩展';
    else if (state.mainTab === 'settings') els.tabTitle.textContent = '设置';
    else els.tabTitle.textContent = state.sessionTitle || '新任务';
    if (els.taskSubtitle) els.taskSubtitle.textContent = state.workspace ? workspaceName(state.workspace) : '';
  }

  function renderSessions() {
    if (!els.sessionList) return;
    els.sessionList.innerHTML = '';
    const q = (state.searchQuery || '').trim().toLowerCase();
    const list = state.sessions
      .filter((s) => !q || String(s.title || '').toLowerCase().includes(q) || String(s.workspace || '').toLowerCase().includes(q))
      .slice(0, 20);
    if (!list.length) {
      const empty = document.createElement('div');
      empty.className = 'session-empty';
      empty.textContent = q ? '没有匹配的任务' : '暂无最近任务';
      els.sessionList.append(empty);
      return;
    }
    for (const item of list) {
      const btn = document.createElement('button');
      btn.className = 'session-item' + (item.id === state.sessionId ? ' active' : '');
      btn.title = `${item.title || '新任务'} · ${item.workspace || ''}`;
      btn.innerHTML = '<span class="session-dot"></span><span class="session-title"></span>';
      $('.session-title', btn).textContent = item.title || '新任务';
      btn.addEventListener('click', () => openSession(item));
      els.sessionList.append(btn);
    }
  }

  async function openSession(item) {
    if (!item) return;
    if (item.id === state.sessionId && (!item.workspace || item.workspace === state.workspace)) {
      setCenterView('chat');
      return;
    }
    state.sessionId = item.id;
    state.sessionTitle = item.title || '新任务';
    localStorage.setItem('shkm.session', state.sessionId);
    if (item.workspace && item.workspace !== state.workspace) {
      state.workspace = item.workspace;
      localStorage.setItem('shkm.workspace', state.workspace);
      rememberWorkspace(state.workspace);
      state.fileRel = '';
      state.editingFile = null;
      if (els.fileEditor) els.fileEditor.classList.add('hidden');
      updateWorkspaceUI();
    }
    updateTopbarTitle();
    renderSessions();
    clearTranscript();
    setCenterView('chat');
    if (state.workspace) await restartPi();
  }

  // ── 历史消息回放 ─────────────────────────────────────────────────────
  function messageText(content) {
    if (!content) return '';
    if (typeof content === 'string') return content;
    if (Array.isArray(content)) {
      return content.map((b) => {
        if (!b) return '';
        if (typeof b === 'string') return b;
        if (b.type === 'text' && typeof b.text === 'string') return b.text;
        return '';
      }).filter(Boolean).join('\n');
    }
    return '';
  }

  function renderHistory(messages) {
    clearTranscript();
    let count = 0;
    for (const msg of messages || []) {
      if (!msg) continue;
      if (msg.role === 'user') {
        const text = messageText(msg.content);
        if (text) { addUserMessage(text); count++; }
      } else if (msg.role === 'assistant') {
        const blocks = Array.isArray(msg.content) ? msg.content : [];
        const thoughts = blocks.filter((b) => b && b.type === 'thinking' && !b.redacted && b.thinking).map((b) => b.thinking);
        const texts = blocks.filter((b) => b && b.type === 'text' && b.text).map((b) => b.text);
        if (thoughts.length || texts.length) {
          const wrap = document.createElement('div');
          wrap.className = 'msg msg-assistant';
          if (thoughts.length) {
            const d = document.createElement('details');
            d.className = 'thinking';
            d.innerHTML = '<summary>思考过程</summary><pre></pre>';
            $('pre', d).textContent = thoughts.join('\n');
            wrap.append(d);
          }
          if (texts.length) {
            const c = document.createElement('div');
            c.className = 'content';
            c.innerHTML = renderMarkdown(texts.join(''));
            wrap.append(c);
          }
          els.messages.append(wrap);
          count++;
        }
        for (const b of blocks) {
          if (b && b.type === 'toolCall') addToolCard(b.id, b.name, b.arguments);
        }
        if (msg.stopReason === 'error' || msg.stopReason === 'aborted') {
          const err = document.createElement('div');
          err.className = 'msg-error';
          err.textContent = msg.stopReason === 'aborted' ? '已中止' : (msg.errorMessage || '模型请求失败');
          els.messages.append(err);
        }
      } else if (msg.role === 'toolResult') {
        finishToolCard(msg.toolCallId, msg.content, msg.isError, null);
      } else if (msg.role === 'custom' || msg.role === 'branchSummary' || msg.role === 'compactionSummary') {
        const t = messageText(msg.content || msg.summary);
        if (t) addSystemMessage(t.slice(0, 800));
      }
    }
    if (!count && state.toolCards.size === 0) ensureWelcome();
    else scrollBottom();
  }

  // ── 插件（Pi get_commands） ──────────────────────────────────────────
  const SOURCE_LABELS = { extension: '扩展命令', prompt: '提示词模板', skill: '技能', command: '命令' };

  function renderPlugins() {
    if (!els.pluginList) return;
    const cmds = state.commands || [];
    if (els.pluginCount) els.pluginCount.textContent = cmds.length ? String(cmds.length) : '';
    els.pluginList.innerHTML = '';
    if (!cmds.length) {
      const empty = document.createElement('div');
      empty.className = 'plugin-empty';
      empty.textContent = '尚未获取到 Pi 命令 / 技能 / 提示词模板。连接 Pi 后点击右上角「刷新」，或在 ~/.pi/agent 安装 Pi 扩展与技能。';
      els.pluginList.append(empty);
      return;
    }
    for (const cmd of cmds) {
      const item = document.createElement('button');
      item.className = 'plugin-item';
      const name = '/' + (cmd.name || '');
      item.innerHTML = '<span class="suggest-ico">⌘</span><span class="plugin-info"><span class="plugin-name"></span><span class="plugin-desc"></span></span><span class="plugin-tag"></span>';
      $('.plugin-name', item).textContent = name;
      $('.plugin-desc', item).textContent = cmd.description || '（无描述）';
      $('.plugin-tag', item).textContent = SOURCE_LABELS[cmd.source] || cmd.source || '命令';
      item.title = `填入 ${name}`;
      item.addEventListener('click', () => {
        switchTab('chat');
        els.input.value = '/' + cmd.name + ' ';
        els.input.focus();
        autoResizeInput();
        toast(`已填入 /${cmd.name}`);
      });
      els.pluginList.append(item);
    }
  }

  // ── Pi RPC 事件处理 ───────────────────────────────────────────────────
  function handlePiRecord(rec) {
    if (!rec || typeof rec !== 'object') return;
    switch (rec.type) {
      case 'agent_start':
        state.busy = true; setBusyUI(); setPiStatus('busy', 'Pi 正在工作…');
        break;
      case 'message_start': {
        const msg = rec.message || {};
        if (msg.role === 'assistant') {
          if (!state.stream) createAssistantStream();
        }
        break;
      }
      case 'message_update': {
        const ev = rec.assistantMessageEvent || {};
        if (ev.type === 'text_delta') {
          if (!state.stream) createAssistantStream();
          state.stream.text += ev.delta || '';
          state.stream.content.textContent = state.stream.text;
          scrollBottom();
        } else if (ev.type === 'thinking_delta') {
          if (!state.stream) createAssistantStream();
          appendThinkingDelta(ev.delta || '');
        }
        break;
      }
      case 'message_end': {
        const msg = rec.message || {};
        if (msg.role === 'assistant') finalizeAssistantMessage(msg);
        break;
      }
      case 'tool_execution_start':
        addToolCard(rec.toolCallId, rec.toolName, rec.args);
        break;
      case 'tool_execution_update':
        updateToolCard(rec.toolCallId, extractResultText(rec.partialResult));
        break;
      case 'tool_execution_end':
        finishToolCard(rec.toolCallId, rec.result, rec.isError, rec.durationMs);
        break;
      case 'agent_settled':
        state.busy = false;
        if (state.stream) finalizeAssistantMessage(null);
        setBusyUI();
        setPiStatus('on', 'Pi 已连接');
        break;
      case 'auto_retry_start':
        addSystemMessage(`请求失败，自动重试（${rec.attempt}/${rec.maxAttempts}）：${rec.errorMessage || ''}`);
        break;
      case 'auto_retry_end':
        if (rec.success === false && rec.finalError) addSystemMessage(`重试失败：${rec.finalError}`, 'msg-error');
        break;
      case 'compaction_start':
        addSystemMessage(`正在压缩上下文（${rec.reason || '手动'}）…`);
        break;
      case 'compaction_end':
        if (rec.errorMessage) addSystemMessage(`上下文压缩失败：${rec.errorMessage}`, 'msg-error');
        else addSystemMessage('上下文压缩完成');
        break;
      case 'thinking_level_changed':
        if (rec.level) { state.currentThinking = rec.level; updateModelChips(); }
        break;
      case 'extension_error':
        addSystemMessage(`扩展错误：${rec.error || ''}`, 'msg-error');
        break;
      case 'response':
        handlePiResponse(rec);
        break;
      default:
        break;
    }
  }

  function handlePiResponse(rec) {
    if (rec.command === 'get_state' && rec.success && rec.data) {
      const data = rec.data;
      if (data.model) state.currentModel = data.model;
      if (data.thinkingLevel) state.currentThinking = data.thinkingLevel;
      updateModelChips();
      if (rec.success) setPiStatus(state.busy ? 'busy' : 'on', state.busy ? 'Pi 正在工作…' : 'Pi 已连接');
      return;
    }
    if (rec.command === 'get_available_models' && rec.success) {
      const list = (rec.data && rec.data.models) || [];
      state.models = Array.isArray(list) ? list : [];
      return;
    }
    if (rec.command === 'get_available_thinking_levels' && rec.success) {
      const levels = (rec.data && rec.data.levels) || [];
      state.thinkingLevels = Array.isArray(levels) ? levels : [];
      updateModelChips();
      return;
    }
    if (rec.command === 'set_model' && rec.success) {
      if (rec.data) { state.currentModel = rec.data; updateModelChips(); }
      return;
    }
    if (rec.command === 'set_thinking_level' && rec.success) {
      return;
    }
    if (rec.command === 'get_commands') {
      if (rec.success) {
        const list = (rec.data && rec.data.commands) || [];
        state.commands = Array.isArray(list) ? list : [];
        renderPlugins();
      }
      return;
    }
    if (rec.command === 'get_messages') {
      if (rec.success && state.loadingHistory) {
        state.loadingHistory = false;
        renderHistory((rec.data && rec.data.messages) || []);
      }
      return;
    }
    if (rec.success === false) {
      const message = rec.error || `Pi 命令失败：${rec.command || '未知'}`;
      if (rec.command === 'prompt' || rec.command === 'steer' || rec.command === 'follow_up') {
        state.busy = false; setBusyUI();
        if (state.stream) finalizeAssistantMessage(null);
        addSystemMessage(message, 'msg-error');
      } else {
        toast(message);
      }
    }
  }

  async function startPi(showToast = true) {
    if (!state.workspace) {
      if (showToast) toast('请先选择工作区文件夹');
      return false;
    }
    if (state.piStarting) return false;
    state.piStarting = true;
    setBusyUI();
    setPiStatus('off', '正在启动 Pi…');
    try {
      const res = await api.pi.start(state.workspace, state.sessionId);
      if (!res || !res.ok) {
        state.loadingHistory = false;
        setPiStatus('err', 'Pi 启动失败');
        addSystemMessage(`Pi 启动失败：${(res && res.error) || '未知错误'}`, 'msg-error');
        return false;
      }
      state.piConnected = true;
      state.loadingHistory = true;
      setPiStatus('on', 'Pi 已连接');
      try {
        await api.pi.send({ id: nextId(), type: 'get_state' });
        await api.pi.send({ id: nextId(), type: 'get_messages' });
        await api.pi.send({ id: nextId(), type: 'get_available_models' });
        await api.pi.send({ id: nextId(), type: 'get_available_thinking_levels' });
        await api.pi.send({ id: nextId(), type: 'get_commands' });
      } catch {}
      return true;
    } catch (err) {
      setPiStatus('err', 'Pi 启动异常');
      addSystemMessage(`Pi 启动异常：${err.message || err}`, 'msg-error');
      return false;
    } finally {
      state.piStarting = false;
      setBusyUI();
    }
  }

  function nextId() { return 'req-' + (++state.cmdId); }

  async function sendPrompt() {
    const text = (els.input.value || '').trim();
    if (!text) return;
    if (!state.workspace) { toast('请先选择工作区文件夹'); return; }
    if (!state.piConnected && !state.piStarting) {
      const started = await startPi(false);
      if (!started) return;
    }
    if (!state.sessionTitle) {
      const t = text.replace(/\s+/g, ' ').trim();
      state.sessionTitle = t.length > 26 ? t.slice(0, 26) + '…' : t;
      upsertSession();
      updateTopbarTitle();
    }
    if (state.busy) {
      addUserMessage('↪ ' + text);
      els.input.value = '';
      autoResizeInput();
      api.pi.send({ type: 'steer', message: text });
      return;
    }
    addUserMessage(text);
    els.input.value = '';
    autoResizeInput();
    state.busy = true;
    setBusyUI();
    const ok = await api.pi.send({ id: nextId(), type: 'prompt', message: text });
    if (!ok) {
      state.busy = false; setBusyUI();
      addSystemMessage('无法写入 Pi 进程（可能已退出），请点右上角「重启 Pi」重试', 'msg-error');
    }
  }

  async function stopAgent() {
    if (!state.busy) return;
    await api.pi.send({ id: nextId(), type: 'abort' });
    setPiStatus('on', 'Pi 已连接');
  }

  async function newChat() {
    state.sessionId = genSessionId();
    state.sessionTitle = '';
    localStorage.setItem('shkm.session', state.sessionId);
    state.busy = false;
    setBusyUI();
    clearTranscript();
    setCenterView('chat');
    updateTopbarTitle();
    renderSessions();
    if (!state.workspace) { toast('请先选择工作区文件夹'); setPiStatus('off', '未选择工作区'); return; }
    await restartPi();
    els.input.focus();
  }

  function autoResizeInput() {
    if (!els.input) return;
    els.input.style.height = 'auto';
    els.input.style.height = Math.min(180, Math.max(36, els.input.scrollHeight)) + 'px';
  }

  // ── 文件浏览 ──────────────────────────────────────────────────────────
  function formatSize(bytes) {
    if (bytes < 1024) return bytes + ' B';
    if (bytes < 1024 * 1024) return (bytes / 1024).toFixed(1) + ' KB';
    return (bytes / 1024 / 1024).toFixed(1) + ' MB';
  }

  async function loadDir(rel) {
    if (!state.workspace) return;
    state.fileRel = rel || '';
    els.filePath.textContent = '/' + state.fileRel;
    els.fileList.innerHTML = '<div class="file-row"><span class="muted">读取中…</span></div>';
    const res = await api.files.list(state.workspace, state.fileRel);
    if (!res || !res.ok) {
      els.fileList.innerHTML = '';
      addFileRowMessage('无法读取目录：' + ((res && res.error) || '未知错误'));
      return;
    }
    els.fileList.innerHTML = '';
    if (!res.entries.length) { addFileRowMessage('（空目录）'); return; }
    for (const entry of res.entries) {
      const row = document.createElement('div');
      row.className = 'file-row' + (entry.isDir ? ' dir' : '');
      row.innerHTML = `<span class="file-ico">${entry.isDir ? '▸' : '·'}</span><span class="file-name"></span><span class="file-size">${entry.isDir ? '' : formatSize(entry.size)}</span>`;
      $('.file-name', row).textContent = entry.name + (entry.isDir ? '/' : '');
      row.addEventListener('click', () => {
        if (entry.isDir) loadDir(entry.rel);
        else openFile(entry.rel);
      });
      els.fileList.append(row);
    }
  }

  function addFileRowMessage(text) {
    const row = document.createElement('div');
    row.className = 'file-row';
    row.innerHTML = '<span class="muted"></span>';
    $('.muted', row).textContent = text;
    els.fileList.append(row);
  }

  function isMarkdownFile(rel) {
    return /\.(md|markdown|mdx)$/i.test(rel || '');
  }

  function renderFilePreview() {
    if (!els.filePreview) return;
    const raw = els.fileContent ? els.fileContent.value : '';
    els.filePreview.innerHTML = isMarkdownFile(state.editingFile) ? renderMarkdown(raw) : '';
  }

  function setPreviewMode(preview) {
    state.previewing = !!preview && isMarkdownFile(state.editingFile);
    if (els.filePreview) els.filePreview.classList.toggle('hidden', !state.previewing);
    if (els.fileContent) els.fileContent.classList.toggle('hidden', state.previewing);
    if (els.togglePreview) els.togglePreview.textContent = state.previewing ? '编辑' : '预览';
    if (state.previewing) renderFilePreview();
  }

  async function openFile(rel) {
    const res = await api.files.read(state.workspace, rel);
    if (!res || !res.ok) { toast('打开失败：' + ((res && res.error) || '未知错误')); return; }
    state.editingFile = rel;
    els.editorName.textContent = rel;
    els.fileContent.value = res.content;
    els.fileEditor.classList.remove('hidden');
    const md = isMarkdownFile(rel);
    if (els.togglePreview) els.togglePreview.classList.toggle('hidden', !md);
    setPreviewMode(md);
  }

  async function saveFile() {
    if (!state.editingFile) return;
    const res = await api.files.write(state.workspace, state.editingFile, els.fileContent.value);
    if (res && res.ok) toast('已保存：' + state.editingFile);
    else toast('保存失败：' + ((res && res.error) || '未知错误'));
  }

  // ── 终端 ──────────────────────────────────────────────────────────────
  function appendTermLine(text, cls = '') {
    const div = document.createElement('div');
    if (cls) div.className = cls;
    div.textContent = text;
    els.termOut.append(div);
    els.termOut.scrollTop = els.termOut.scrollHeight;
    return div;
  }

  async function runTerminalCommand() {
    const command = (els.termInput.value || '').trim();
    if (!command) return;
    if (!state.workspace) { toast('请先选择工作区文件夹'); return; }
    els.termInput.value = '';
    appendTermLine('$ ' + command, 'term-cmd');
    const id = 'shell-' + (Date.now() + '-' + Math.random().toString(36).slice(2, 7));
    const outDiv = appendTermLine('', '');
    outDiv.style.whiteSpace = 'pre-wrap';
    state.termStreams.set(id, outDiv);
    state.activeShellId = id;
    const res = await api.shell.run(state.workspace, command, id);
    if (!res || !res.ok) {
      outDiv.textContent = '启动失败：' + ((res && res.error) || '未知错误');
      state.termStreams.delete(id);
      if (state.activeShellId === id) state.activeShellId = null;
    }
  }

  // ── 设置与初始化 ──────────────────────────────────────────────────────
  async function refreshSettingsStatus() {
    const info = await api.pi.status();
    const ver = $('#setPiVersion');
    const conn = $('#setPiConn');
    const cfg = $('#setPiConfig');
    if (ver) ver.textContent = info.version || '未找到 pi 命令（请安装 Pi CLI 并加入 PATH）';
    if (conn) conn.textContent = state.piConnected ? '已连接' : (info.connected ? '已连接' : '未连接');
    if (cfg) cfg.textContent = info.configDir || '—';
    if (!info.version && info.error) toast('Pi CLI 检测失败：' + info.error);
  }

  async function refreshAppInfo() {
    const info = await api.appInfo();
    const ver = $('#setAppVersion');
    const plat = $('#setPlatform');
    const cfg = $('#setPiConfig');
    if (ver) ver.textContent = info.version;
    if (plat) plat.textContent = `${info.platform} · ${info.home}`;
    if (cfg) cfg.textContent = info.piConfigDir;
  }

  function updateNavActive() {
    $$('.nav-item').forEach((b) => {
      const tab = b.dataset.tab;
      let active = false;
      if (tab === 'plugins' || tab === 'settings') active = state.mainTab === tab;
      else if (tab === 'files' || tab === 'terminal') active = state.rightOpen && state.rightTab === tab && state.mainTab === 'chat';
      b.classList.toggle('active', active);
    });
  }

  function setCenterView(name) {
    state.mainTab = name;
    state.tab = name;
    $$('.center-pane .view').forEach((v) => {
      const isRight = v.classList.contains('right-view');
      if (!isRight) v.classList.toggle('active', v.id === 'view-' + name);
    });
    updateNavActive();
    updateTopbarTitle();
  }

  function selectRightTab(name) {
    state.rightTab = name;
    $$('.right-tab').forEach((b) => b.classList.toggle('active', b.dataset.right === name));
    $$('.right-view').forEach((v) => v.classList.toggle('active', v.id === 'view-' + name));
    if (name === 'files') {
      if (state.workspace) loadDir(state.fileRel);
      else if (els.fileList) els.fileList.innerHTML = '<div class="file-row"><span class="muted">请选择工作区文件夹</span></div>';
    }
    if (name === 'terminal' && els.termCwd) els.termCwd.textContent = state.workspace || '未选择工作区';
    updateNavActive();
  }

  function setRightOpen(open) {
    state.rightOpen = !!open;
    if (els.rightPane) els.rightPane.classList.toggle('hidden-pane', !state.rightOpen);
    if (els.toggleRightPane) els.toggleRightPane.classList.toggle('active', state.rightOpen);
    if (state.rightOpen) selectRightTab(state.rightTab);
    updateNavActive();
  }

  function switchTab(tab) {
    if (tab === 'files' || tab === 'terminal') {
      if (state.mainTab !== 'chat') setCenterView('chat');
      state.rightTab = tab;
      setRightOpen(true);
      selectRightTab(tab);
      if (!state.workspace) toast('请先选择工作区文件夹');
      return;
    }
    setCenterView(tab);
    if (tab === 'plugins') {
      renderPlugins();
      if (state.piConnected) api.pi.send({ id: nextId(), type: 'get_commands' });
    }
    if (tab === 'settings') { refreshSettingsStatus(); refreshAppInfo(); }
  }

  function updateWorkspaceUI() {
    const name = workspaceName(state.workspace);
    if (els.projectName) els.projectName.textContent = name;
    if (els.workspacePath) els.workspacePath.textContent = state.workspace || '';
    const pick = $('#pickWorkspace');
    if (pick) pick.title = state.workspace ? `工作区：${state.workspace}（点击切换）` : '选择工作区文件夹';
    if (els.termCwd) els.termCwd.textContent = state.workspace || '未选择工作区';
    updateTopbarTitle();
  }

  async function applyWorkspace(path) {
    if (!path) return;
    const changed = path !== state.workspace;
    state.workspace = path;
    localStorage.setItem('shkm.workspace', path);
    rememberWorkspace(path);
    if (changed) {
      state.sessionId = genSessionId();
      state.sessionTitle = '';
      localStorage.setItem('shkm.session', state.sessionId);
    }
    updateWorkspaceUI();
    renderSessions();
    state.fileRel = '';
    state.editingFile = null;
    if (els.fileEditor) els.fileEditor.classList.add('hidden');
    clearTranscript();
    setCenterView('chat');
    state.piConnected = false;
    state.busy = false;
    setBusyUI();
    await startPi(true);
    if (state.rightOpen && state.rightTab === 'files') loadDir('');
  }

  async function restartPi() {
    state.busy = false;
    state.piConnected = false;
    state.stream = null;
    setBusyUI();
    await api.pi.stop();
    setPiStatus('off', '正在重启 Pi…');
    await startPi(true);
  }

  function bindEvents() {
    // 自定义标题栏窗口控制（三色圆点：关闭 / 最小化 / 最大化）
    $('#winMin')?.addEventListener('click', () => api.window.minimize());
    $('#winMax')?.addEventListener('click', () => api.window.toggleMaximize());
    $('#winClose')?.addEventListener('click', () => api.window.close());
    api.window.onMaximized((max) => {
      const btn = $('#winMax');
      if (btn) { btn.title = max ? '还原' : '最大化'; btn.setAttribute('aria-label', btn.title); }
    });
    $('#sidebarToggle')?.addEventListener('click', () => {
      els.sidebar?.classList.toggle('collapsed');
    });
    $('#tbBack')?.addEventListener('click', () => switchTab('chat'));

    // 模型/思考等级选择
    els.modelChip?.addEventListener('click', (e) => { e.stopPropagation(); toggleModelMenu(); });
    els.thinkingChip?.addEventListener('click', (e) => { e.stopPropagation(); toggleThinkingMenu(); });
    document.addEventListener('click', (e) => {
      if (!e.target.closest('.menu') && !e.target.closest('.model-chip') && !e.target.closest('.mode-pill')) hideMenus();
    });
    document.addEventListener('keydown', (e) => { if (e.key === 'Escape') hideMenus(); });

    // 侧栏
    const pickFolder = async () => {
      const path = await api.pickFolder();
      if (path) await applyWorkspace(path);
    };
    $('#pickWorkspace').addEventListener('click', pickFolder);
    $('#pickWorkspacePlus')?.addEventListener('click', pickFolder);
    $('#newChat').addEventListener('click', newChat);
    $$('.nav-item').forEach((b) => b.addEventListener('click', () => switchTab(b.dataset.tab)));
    $('#settingsCard')?.addEventListener('click', () => switchTab('settings'));
    $('#searchBtn')?.addEventListener('click', () => {
      els.searchWrap?.classList.toggle('hidden');
      if (els.searchWrap && !els.searchWrap.classList.contains('hidden')) els.searchInput?.focus();
      else { state.searchQuery = ''; if (els.searchInput) els.searchInput.value = ''; renderSessions(); }
    });
    els.searchInput?.addEventListener('input', () => {
      state.searchQuery = els.searchInput.value || '';
      renderSessions();
    });
    $('#bellBtn')?.addEventListener('click', () => {
      toast(state.piConnected ? `Pi 已连接 · ${state.sessionTitle || '新任务'}` : 'Pi 尚未连接');
    });

    // 右侧面板
    $('#toggleRightPane')?.addEventListener('click', () => setRightOpen(!state.rightOpen));
    $('#closeRightPane')?.addEventListener('click', () => setRightOpen(false));
    $$('.right-tab').forEach((b) => b.addEventListener('click', () => {
      state.rightTab = b.dataset.right;
      setRightOpen(true);
      selectRightTab(state.rightTab);
    }));
    $('#pluginsRefresh')?.addEventListener('click', () => {
      if (state.piConnected) api.pi.send({ id: nextId(), type: 'get_commands' });
      renderPlugins();
    });
    $('#setOpenConfigPlugins')?.addEventListener('click', async () => {
      const dir = await api.pi.openConfigDir();
      toast('已打开：' + dir);
    });

    // 对话
    els.sendBtn.addEventListener('click', sendPrompt);
    els.stopBtn.addEventListener('click', stopAgent);
    els.input.addEventListener('input', autoResizeInput);
    els.input.addEventListener('keydown', (e) => {
      if (e.key === 'Enter' && !e.shiftKey && !e.isComposing) {
        e.preventDefault();
        sendPrompt();
      }
    });
    $('#restartPi').addEventListener('click', restartPi);

    // 消息区点击（建议卡片 / 复制代码 / 打开链接）
    els.messages.addEventListener('click', (e) => {
      const suggest = e.target.closest('.suggest-card');
      if (suggest) {
        els.input.value = suggest.getAttribute('data-prompt') || '';
        els.input.focus();
        autoResizeInput();
        return;
      }
      const copyBtn = e.target.closest('[data-copy]');
      if (copyBtn) {
        const text = decodeURIComponent(copyBtn.getAttribute('data-copy') || '');
        navigator.clipboard.writeText(text).then(() => {
          const old = copyBtn.textContent; copyBtn.textContent = '已复制';
          setTimeout(() => { copyBtn.textContent = old; }, 1200);
        }).catch(() => toast('复制失败'));
        return;
      }
      const link = e.target.closest('[data-href]');
      if (link) api.openExternal(link.getAttribute('data-href'));
    });

    // 文件
    $('#filesUp').addEventListener('click', () => {
      if (!state.fileRel) return;
      const parent = state.fileRel.split('/').slice(0, -1).join('/');
      loadDir(parent);
    });
    $('#filesRefresh').addEventListener('click', () => loadDir(state.fileRel));
    $('#saveFile').addEventListener('click', saveFile);
    $('#closeEditor').addEventListener('click', () => {
      els.fileEditor.classList.add('hidden');
      state.editingFile = null;
      state.previewing = false;
      if (els.filePreview) els.filePreview.innerHTML = '';
    });
    $('#togglePreview')?.addEventListener('click', () => setPreviewMode(!state.previewing));
    $('#filePreview')?.addEventListener('click', (e) => {
      const copyBtn = e.target.closest('[data-copy]');
      if (copyBtn) {
        navigator.clipboard.writeText(decodeURIComponent(copyBtn.getAttribute('data-copy') || '')).then(() => toast('已复制')).catch(() => toast('复制失败'));
        return;
      }
      const link = e.target.closest('[data-href]');
      if (link) api.openExternal(link.getAttribute('data-href'));
    });

    // 终端
    $('#termRun').addEventListener('click', runTerminalCommand);
    els.termInput.addEventListener('keydown', (e) => { if (e.key === 'Enter') { e.preventDefault(); runTerminalCommand(); } });
    $('#termClear').addEventListener('click', () => { els.termOut.innerHTML = ''; });
    $('#termKill').addEventListener('click', () => {
      if (state.activeShellId) { api.shell.kill(state.activeShellId); state.activeShellId = null; }
    });

    // 设置
    $('#setOpenConfig').addEventListener('click', async () => {
      const dir = await api.pi.openConfigDir();
      toast('已打开：' + dir);
    });
    $('#setRestartPi').addEventListener('click', restartPi);
    $('#setRefreshStatus').addEventListener('click', refreshSettingsStatus);
    $$('[data-theme-set]').forEach((b) => b.addEventListener('click', () => setTheme(b.getAttribute('data-theme-set'))));
    $$('[data-open-url]').forEach((b) => b.addEventListener('click', () => api.openExternal(b.getAttribute('data-open-url'))));
  }

  function bindIpc() {
    api.pi.onRecord(handlePiRecord);
    api.pi.onStderr((chunk) => {
      const text = String(chunk || '').trim();
      if (text) console.warn('[pi stderr]', text);
    });
    api.pi.onExit((info) => {
      const wasConnected = state.piConnected;
      state.piConnected = false;
      state.busy = false;
      state.stream = null;
      setBusyUI();
      setPiStatus('err', 'Pi 已断开');
      if (wasConnected) {
        addSystemMessage(`Pi 已退出（code=${info.code}${info.error ? ', ' + info.error : ''}）。可点右上角「重启 Pi」重新连接。`, 'msg-error');
      }
    });
    api.shell.onOutput(({ id, delta }) => {
      const el = state.termStreams.get(id);
      if (el) {
        el.textContent = (el.textContent + delta).slice(-200000);
        els.termOut.scrollTop = els.termOut.scrollHeight;
      }
    });
    api.shell.onExit(({ id, code, error }) => {
      const el = state.termStreams.get(id);
      if (el && (code !== 0 || error)) {
        const note = document.createElement('div');
        note.className = 'term-exit';
        note.textContent = error ? `[启动失败: ${error}]` : `[退出码 ${code}]`;
        el.after(note);
      }
      state.termStreams.delete(id);
      if (state.activeShellId === id) state.activeShellId = null;
    });
  }

  async function init() {
    cacheEls();
    loadSessions();
    bindEvents();
    bindIpc();
    applyTheme();
    Starfield.start();
    updateWorkspaceUI();
    renderRecentWorkspaces();
    renderSessions();
    renderPlugins();
    updateModelChips();
    setCenterView('chat');
    setRightOpen(window.innerWidth >= 1080);
    ensureWelcome();
    autoResizeInput();
    refreshAppInfo();
    setBusyUI();
    if (state.rightOpen) selectRightTab(state.rightTab);
    // 先完成首屏绘制，再在下一帧启动 Pi，避免冷启动等待 Pi 进程/历史消息阻塞界面显示
    const bootPi = async () => {
      if (state.workspace) {
        await startPi(false);
      } else {
        setPiStatus('off', '未选择工作区');
        setRightOpen(false);
      }
    };
    if (state.workspace) {
      requestAnimationFrame(() => { setTimeout(bootPi, 0); });
    } else {
      setPiStatus('off', '未选择工作区');
      setRightOpen(false);
    }
  }

  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', init);
  else init();
})();
