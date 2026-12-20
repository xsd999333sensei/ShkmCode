(() => {
  'use strict';
  const api = window.mimoDesktop;
  const $ = (sel) => document.querySelector(sel);
  const els = {};
  let term = null;
  let fitAddon = null;
  let currentCwd = '';
  let started = false;
  let fitTimer = null;

  function cacheEls() {
    els.wrap = $('#terminalWrap');
    els.workspaceLabel = $('#workspaceLabel');
    els.overlay = $('#overlay');
    els.overlayTitle = $('#overlayTitle');
    els.overlayDesc = $('#overlayDesc');
    els.overlayRetry = $('#overlayRetry');
  }

  function showOverlay(title, desc, retry = false) {
    if (!els.overlay) return;
    els.overlayTitle.textContent = title;
    els.overlayDesc.textContent = desc || '';
    els.overlayRetry.classList.toggle('hidden', !retry);
    els.overlay.classList.remove('hidden');
  }

  function hideOverlay() {
    els.overlay?.classList.add('hidden');
  }

  function basename(path) {
    if (!path) return '未选择目录';
    const parts = String(path).split(/[\\/]/).filter(Boolean);
    return parts[parts.length - 1] || path;
  }

  function updateWorkspaceUI() {
    if (els.workspaceLabel) {
      els.workspaceLabel.textContent = currentCwd || '未选择目录';
      els.workspaceLabel.parentElement.title = `工作目录：${currentCwd}（点击切换）`;
    }
    document.title = `MiMoCode · ${basename(currentCwd)}`;
  }

  function fitTerminal() {
    if (!term || !fitAddon) return;
    try {
      fitAddon.fit();
      api.pty.resize(term.cols, term.rows);
    } catch {}
  }

  function scheduleFit() {
    clearTimeout(fitTimer);
    fitTimer = setTimeout(fitTerminal, 40);
  }

  function initTerminal() {
    if (!window.Terminal) {
      showOverlay('xterm.js 未加载', '请确认 node_modules/@xterm/xterm 已安装', false);
      return;
    }
    term = new window.Terminal({
      allowProposedApi: true,
      cursorBlink: true,
      cursorStyle: 'block',
      fontFamily: '"Cascadia Mono", "JetBrains Mono", Consolas, "Microsoft YaHei UI", monospace',
      fontSize: 14,
      lineHeight: 1.2,
      letterSpacing: 0,
      scrollback: 12000,
      allowTransparency: false,
      theme: {
        background: '#0a0a0a',
        foreground: '#eeeeee',
        cursor: '#FF6A00',
        cursorAccent: '#0a0a0a',
        selectionBackground: 'rgba(255, 106, 0, 0.32)',
        black: '#0a0a0a',
        red: '#FB7185',
        green: '#FF6A00',
        yellow: '#e5c07b',
        blue: '#818CF8',
        magenta: '#FF8A3C',
        cyan: '#FF8A3C',
        white: '#eeeeee',
        brightBlack: '#808080',
        brightRed: '#fda4af',
        brightGreen: '#FF8A3C',
        brightYellow: '#f6d58e',
        brightBlue: '#a5b4fc',
        brightMagenta: '#ffb07a',
        brightCyan: '#ffb07a',
        brightWhite: '#ffffff'
      }
    });
    const FitCtor = window.FitAddon && (window.FitAddon.FitAddon || window.FitAddon);
    if (FitCtor) {
      fitAddon = new FitCtor();
      term.loadAddon(fitAddon);
    }
    term.open(els.wrap);
    try { term.focus(); } catch {}

    term.attachCustomKeyEventHandler((e) => {
      if (e.type !== 'keydown') return true;
      if (e.ctrlKey && e.shiftKey && e.code === 'KeyC') {
        const sel = term.getSelection();
        if (sel) navigator.clipboard.writeText(sel).catch(() => {});
        return false;
      }
      if (e.ctrlKey && e.shiftKey && e.code === 'KeyV') {
        navigator.clipboard.readText().then((text) => { if (text) term.paste(text); }).catch(() => {});
        return false;
      }
      if (e.ctrlKey && e.shiftKey && e.code === 'KeyA') {
        term.selectAll();
        return false;
      }
      return true;
    });

    term.onData((data) => { api.pty.write(data); });
    term.onResize(({ cols, rows }) => { api.pty.resize(cols, rows); });
  }

  async function startMimo(cwd) {
    if (!cwd) return;
    currentCwd = cwd;
    localStorage.setItem('shkm.workspace', cwd);
    updateWorkspaceUI();
    if (!term) return;
    showOverlay('正在启动 MiMoCode…', '官方开源 MiMo-Code TUI v0.1.18');
    try {
      if (term) term.reset();
      fitTerminal();
      const res = await api.pty.start(cwd);
      if (!res || !res.ok) {
        showOverlay('MiMoCode 启动失败', (res && res.error) || '未知错误', true);
        return;
      }
      started = true;
      hideOverlay();
      scheduleFit();
      try { term.focus(); } catch {}
    } catch (err) {
      showOverlay('MiMoCode 启动异常', err && err.message ? err.message : String(err), true);
    }
  }

  async function restartIn(cwd) {
    await api.pty.stop().catch(() => {});
    await startMimo(cwd || currentCwd);
  }

  function bindEvents() {
    $('#winMin')?.addEventListener('click', () => api.window.minimize());
    $('#winMax')?.addEventListener('click', () => api.window.toggleMaximize());
    $('#winClose')?.addEventListener('click', () => api.window.close());
    api.window.onMaximized((max) => {
      const btn = $('#winMax');
      if (btn) btn.title = max ? '还原' : '最大化';
    });
    $('#pickFolder')?.addEventListener('click', async () => {
      const dir = await api.pickFolder();
      if (dir) await restartIn(dir);
    });
    $('#restartBtn')?.addEventListener('click', () => restartIn(currentCwd));
    $('#overlayRetry')?.addEventListener('click', () => restartIn(currentCwd));
    els.wrap.addEventListener('click', () => { try { term && term.focus(); } catch {} });
    window.addEventListener('resize', scheduleFit);
    if (window.ResizeObserver) new ResizeObserver(scheduleFit).observe(els.wrap);
    api.pty.onData((data) => { if (term) term.write(data); });
    api.pty.onExit((info) => {
      started = false;
      const code = info && info.exitCode;
      showOverlay('MiMoCode 已退出', `退出码：${code == null ? '未知' : code}`, true);
    });
  }

  async function init() {
    cacheEls();
    const info = await api.appInfo();
    const saved = localStorage.getItem('shkm.workspace');
    currentCwd = (saved && saved.trim()) ? saved : info.home;
    updateWorkspaceUI();
    initTerminal();
    bindEvents();
    if (!term) return;
    await startMimo(currentCwd);
  }

  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', init);
  else init();
})();
