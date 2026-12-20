const { app, BrowserWindow, ipcMain, dialog, shell } = require('electron');
const { spawn, exec } = require('child_process');
const path = require('path');
const fs = require('fs');
const os = require('os');

let mainWindow = null;

/** @type {{ proc: import('child_process').ChildProcess|null, buffer: string, cwd: string|null, idSeq: number }} */
const piState = { proc: null, buffer: '', cwd: null, idSeq: 0 };
const shellProcs = new Map();

function createWindow() {
  mainWindow = new BrowserWindow({
    width: 1380,
    height: 880,
    minWidth: 960,
    minHeight: 620,
    frame: false,
    show: false,
    backgroundColor: '#FAF8F4',
    autoHideMenuBar: true,
    title: 'ShkmCode',
    icon: path.join(__dirname, 'assets', process.platform === 'win32' ? 'icon.ico' : 'icon.png'),
    webPreferences: {
      preload: path.join(__dirname, 'preload.js'),
      contextIsolation: true,
      nodeIntegration: false,
      sandbox: false
    }
  });
  mainWindow.once('ready-to-show', () => { if (mainWindow && !mainWindow.isDestroyed()) mainWindow.show(); });
  mainWindow.loadFile(path.join(__dirname, 'renderer', 'index.html'));
  const notifyMax = () => sendToRenderer('win:maximized', mainWindow ? mainWindow.isMaximized() : false);
  mainWindow.on('maximize', notifyMax);
  mainWindow.on('unmaximize', notifyMax);
  mainWindow.on('enter-full-screen', notifyMax);
  mainWindow.on('leave-full-screen', notifyMax);
  if (process.env.SHKMCODE_SMOKE === '1') {
    setTimeout(() => { try { app.quit(); } catch {} }, 2500);
  }
  mainWindow.on('closed', () => { mainWindow = null; stopPi(); });
}

function sendToRenderer(channel, payload) {
  if (mainWindow && !mainWindow.isDestroyed()) {
    mainWindow.webContents.send(channel, payload);
  }
}

// ── Pi RPC ────────────────────────────────────────────────────────────────

function stopPi() {
  const proc = piState.proc;
  piState.proc = null;
  piState.buffer = '';
  if (proc) {
    // 主动停止旧进程时移除监听，避免旧进程的 close 事件把新会话误判为断开
    try { proc.removeAllListeners(); } catch {}
    try { proc.stdout && proc.stdout.removeAllListeners(); proc.stderr && proc.stderr.removeAllListeners(); proc.stdin && proc.stdin.removeAllListeners(); } catch {}
    try { proc.stdin.end(); } catch {}
    setTimeout(() => { try { if (!proc.killed) proc.kill(); } catch {} }, 800);
  }
}

function startPi(cwd, sessionId) {
  stopPi();
  piState.cwd = cwd || os.homedir();
  piState.buffer = '';
  if (!fs.existsSync(piState.cwd)) {
    throw new Error(`工作区不存在: ${piState.cwd}`);
  }
  const isWin = process.platform === 'win32';
  // 使用独立会话目录保存 Pi 会话（用于侧栏「最近」任务恢复）；严格校验 sessionId 避免 shell 注入
  const env = { ...process.env };
  const safeSessionId = typeof sessionId === 'string' && /^[A-Za-z0-9._-]{1,96}$/.test(sessionId) ? sessionId : '';
  let command = 'pi --mode rpc --no-session';
  if (safeSessionId) {
    const sessionDir = path.join(app.getPath('userData'), 'pi-sessions');
    try { fs.mkdirSync(sessionDir, { recursive: true }); } catch {}
    env.PI_CODING_AGENT_SESSION_DIR = sessionDir;
    command = `pi --mode rpc --session-id ${safeSessionId}`;
  }
  piState.sessionId = safeSessionId || '';
  const proc = isWin
    ? spawn(process.env.ComSpec || 'cmd.exe', ['/d', '/s', '/c', command], {
        cwd: piState.cwd, env, windowsHide: true
      })
    : spawn('/bin/sh', ['-lc', command], { cwd: piState.cwd, env });
  piState.proc = proc;
  proc.stdout.setEncoding('utf8');
  proc.stdout.on('data', (chunk) => {
    piState.buffer += chunk;
    let idx;
    while ((idx = piState.buffer.indexOf('\n')) >= 0) {
      let line = piState.buffer.slice(0, idx);
      piState.buffer = piState.buffer.slice(idx + 1);
      if (line.endsWith('\r')) line = line.slice(0, -1);
      if (!line.trim()) continue;
      try {
        const record = JSON.parse(line);
        sendToRenderer('pi:record', record);
      } catch (e) {
        sendToRenderer('pi:stderr', `无法解析 Pi 输出: ${line.slice(0, 300)}`);
      }
    }
  });
  proc.stderr.setEncoding('utf8');
  proc.stderr.on('data', (chunk) => sendToRenderer('pi:stderr', chunk));
  proc.on('error', (err) => {
    sendToRenderer('pi:exit', { code: -1, error: err.message });
  });
  proc.on('close', (code, signal) => {
    if (piState.proc === proc) piState.proc = null;
    sendToRenderer('pi:exit', { code, signal });
  });
  return { ok: true, cwd: piState.cwd };
}

function sendPiCommand(payload) {
  const proc = piState.proc;
  if (!proc || !proc.stdin || proc.stdin.destroyed) return false;
  const line = JSON.stringify(payload) + '\n';
  try { proc.stdin.write(line); return true; } catch { return false; }
}

// ── 文件系统 ───────────────────────────────────────────────────────────────

function safeResolve(root, rel) {
  const base = path.resolve(root);
  const target = path.resolve(base, rel || '.');
  const relCheck = path.relative(base, target);
  if (relCheck.startsWith('..') || path.isAbsolute(relCheck)) {
    throw new Error('路径超出工作区范围');
  }
  return { base, target };
}

ipcMain.handle('app:info', () => ({
  home: os.homedir(),
  platform: process.platform,
  version: app.getVersion(),
  piConfigDir: path.join(os.homedir(), '.pi', 'agent')
}));

ipcMain.handle('dialog:pickFolder', async () => {
  const result = await dialog.showOpenDialog(mainWindow, {
    properties: ['openDirectory', 'createDirectory'],
    title: '选择工作区文件夹'
  });
  if (result.canceled || !result.filePaths.length) return null;
  return result.filePaths[0];
});

ipcMain.handle('pi:start', (_evt, cwd, sessionId) => {
  try { return startPi(cwd, sessionId); }
  catch (err) { return { ok: false, error: err.message }; }
});

ipcMain.handle('pi:send', (_evt, payload) => sendPiCommand(payload));
ipcMain.handle('pi:stop', () => { stopPi(); return true; });

ipcMain.handle('pi:status', () => new Promise((resolve) => {
  exec('pi --version', { timeout: 8000, windowsHide: true }, (err, stdout, stderr) => {
    resolve({
      connected: !!(piState.proc && !piState.proc.killed),
      version: err ? null : (stdout || '').trim(),
      error: err ? (stderr || err.message || '').trim().slice(0, 400) : null,
      configDir: path.join(os.homedir(), '.pi', 'agent')
    });
  });
}));

ipcMain.handle('pi:openConfigDir', async () => {
  const dir = path.join(os.homedir(), '.pi', 'agent');
  try { fs.mkdirSync(dir, { recursive: true }); } catch {}
  await shell.openPath(dir);
  return dir;
});

// ── 文件浏览 ──────────────────────────────────────────────────────────────

ipcMain.handle('files:list', (_evt, { root, rel }) => {
  try {
    const { target } = safeResolve(root, rel);
    const entries = fs.readdirSync(target, { withFileTypes: true })
      .filter((e) => e.name !== 'node_modules' && e.name !== '.git')
      .map((e) => {
        const full = path.join(target, e.name);
        let size = 0;
        try { if (!e.isDirectory()) size = fs.statSync(full).size; } catch {}
        const relPath = path.relative(path.resolve(root), full).split(path.sep).join('/');
        return { name: e.name, rel: relPath, isDir: e.isDirectory(), size };
      })
      .sort((a, b) => (a.isDir === b.isDir ? a.name.localeCompare(b.name) : (a.isDir ? -1 : 1)));
    return { ok: true, entries };
  } catch (err) {
    return { ok: false, error: err.message };
  }
});

ipcMain.handle('files:read', (_evt, { root, rel }) => {
  try {
    const { target } = safeResolve(root, rel);
    const stat = fs.statSync(target);
    if (stat.size > 1024 * 1024) return { ok: false, error: '文件超过 1MB，暂不支持在应用内编辑' };
    return { ok: true, content: fs.readFileSync(target, 'utf8') };
  } catch (err) {
    return { ok: false, error: err.message };
  }
});

ipcMain.handle('files:write', (_evt, { root, rel, content }) => {
  try {
    const { target } = safeResolve(root, rel);
    fs.mkdirSync(path.dirname(target), { recursive: true });
    fs.writeFileSync(target, content, 'utf8');
    return { ok: true };
  } catch (err) {
    return { ok: false, error: err.message };
  }
});

// ── 终端命令 ──────────────────────────────────────────────────────────────

ipcMain.handle('shell:run', (_evt, { cwd, command, id }) => {
  try {
    if (!command || !command.trim()) return { ok: false, error: '命令为空' };
    const isWin = process.platform === 'win32';
    const proc = isWin
      ? spawn(process.env.ComSpec || 'cmd.exe', ['/d', '/s', '/c', command], { cwd, env: process.env, windowsHide: true })
      : spawn('/bin/sh', ['-lc', command], { cwd, env: process.env });
    shellProcs.set(id, proc);
    const emit = (delta) => sendToRenderer('shell:output', { id, delta });
    proc.stdout.setEncoding('utf8');
    proc.stderr.setEncoding('utf8');
    proc.stdout.on('data', emit);
    proc.stderr.on('data', emit);
    proc.on('error', (err) => { sendToRenderer('shell:exit', { id, code: -1, error: err.message }); shellProcs.delete(id); });
    proc.on('close', (code) => { sendToRenderer('shell:exit', { id, code }); shellProcs.delete(id); });
    return { ok: true };
  } catch (err) {
    return { ok: false, error: err.message };
  }
});

ipcMain.handle('shell:kill', (_evt, id) => {
  const proc = shellProcs.get(id);
  if (proc) { try { proc.kill(); } catch {} shellProcs.delete(id); return true; }
  return false;
});

ipcMain.handle('app:openExternal', (_evt, url) => {
  if (typeof url === 'string' && /^https?:\/\//i.test(url)) shell.openExternal(url);
  return true;
});

ipcMain.handle('win:minimize', () => { if (mainWindow) mainWindow.minimize(); return true; });
ipcMain.handle('win:toggleMaximize', () => {
  if (!mainWindow) return false;
  if (mainWindow.isMaximized()) mainWindow.unmaximize(); else mainWindow.maximize();
  return mainWindow.isMaximized();
});
ipcMain.handle('win:close', () => { if (mainWindow) mainWindow.close(); return true; });
ipcMain.handle('win:isMaximized', () => (mainWindow ? mainWindow.isMaximized() : false));

if (process.platform === 'win32') app.setAppUserModelId('com.shkmcode.windows');
const gotLock = app.requestSingleInstanceLock();
if (!gotLock) {
  app.quit();
} else {
  app.on('second-instance', () => {
    if (mainWindow) {
      if (mainWindow.isMinimized()) mainWindow.restore();
      mainWindow.show();
      mainWindow.focus();
    }
  });
  app.whenReady().then(() => {
    createWindow();
    app.on('activate', () => { if (BrowserWindow.getAllWindows().length === 0) createWindow(); });
  });
}

app.on('window-all-closed', () => {
  stopPi();
  if (process.platform !== 'darwin') app.quit();
});

app.on('before-quit', () => stopPi());
