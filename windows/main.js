const { app, BrowserWindow, ipcMain, dialog, shell, Menu } = require('electron');
const path = require('path');
const fs = require('fs');
const os = require('os');
let pty = null;
try { pty = require('node-pty'); } catch (err) { console.error('[node-pty load failed]', err && err.message); }

let mainWindow = null;
let ptyProc = null;
let currentCwd = os.homedir();

function sendToRenderer(channel, payload) {
  if (mainWindow && !mainWindow.isDestroyed()) mainWindow.webContents.send(channel, payload);
}

function mimoBinary() {
  return app.isPackaged
    ? path.join(process.resourcesPath, 'mimo.exe')
    : path.join(__dirname, 'resources', 'mimo.exe');
}

function stopPty() {
  const proc = ptyProc;
  ptyProc = null;
  if (proc) {
    try { proc.kill(); } catch {}
  }
}

function startPty(cwd) {
  if (!pty) throw new Error('node-pty 未加载');
  stopPty();
  const bin = mimoBinary();
  if (!fs.existsSync(bin)) throw new Error(`未找到官方 MiMoCode 可执行文件：${bin}`);
  let target = cwd && fs.existsSync(cwd) ? cwd : os.homedir();
  try { if (!fs.statSync(target).isDirectory()) target = os.homedir(); } catch { target = os.homedir(); }
  currentCwd = target;
  const env = {
    ...process.env,
    TERM: 'xterm-256color',
    COLORTERM: 'truecolor',
    TERM_PROGRAM: 'ShkmCode',
    LANG: process.env.LANG || 'zh_CN.UTF-8',
    LC_ALL: process.env.LC_ALL || ''
  };
  if (!env.LC_ALL) delete env.LC_ALL;
  const proc = pty.spawn(bin, [], {
    name: 'xterm-256color',
    cols: 120,
    rows: 34,
    cwd: target,
    env,
    useConpty: true
  });
  ptyProc = proc;
  proc.onData((data) => sendToRenderer('pty:data', data));
  proc.onExit((evt) => {
    if (ptyProc === proc) ptyProc = null;
    sendToRenderer('pty:exit', { exitCode: evt && evt.exitCode, signal: evt && evt.signal });
  });
  return { ok: true, cwd: target, pid: proc.pid, bin };
}

function createWindow() {
  mainWindow = new BrowserWindow({
    width: 1380,
    height: 880,
    minWidth: 920,
    minHeight: 580,
    frame: false,
    show: false,
    backgroundColor: '#0a0a0a',
    autoHideMenuBar: true,
    title: 'MiMoCode',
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
  mainWindow.on('closed', () => { mainWindow = null; stopPty(); });
  if (process.env.SHKMCODE_SMOKE === '1') {
    setTimeout(() => { try { app.quit(); } catch {} }, 2500);
  }
}

ipcMain.handle('pty:start', (_evt, cwd) => {
  try { return startPty(cwd); }
  catch (err) { return { ok: false, error: err && err.message ? err.message : String(err) }; }
});
ipcMain.handle('pty:write', (_evt, data) => {
  if (!ptyProc || typeof data !== 'string') return false;
  try { ptyProc.write(data); return true; } catch { return false; }
});
ipcMain.handle('pty:resize', (_evt, cols, rows) => {
  if (!ptyProc) return false;
  const c = Math.max(20, Math.min(500, Number(cols) || 120));
  const r = Math.max(5, Math.min(200, Number(rows) || 34));
  try { ptyProc.resize(c, r); return true; } catch { return false; }
});
ipcMain.handle('pty:stop', () => { stopPty(); return true; });

ipcMain.handle('dialog:pickFolder', async () => {
  const result = await dialog.showOpenDialog(mainWindow, {
    properties: ['openDirectory', 'createDirectory'],
    title: '选择 MiMoCode 工作目录',
    defaultPath: currentCwd
  });
  if (result.canceled || !result.filePaths.length) return null;
  return result.filePaths[0];
});
ipcMain.handle('app:info', () => ({
  home: os.homedir(),
  platform: process.platform,
  version: app.getVersion(),
  mimoVersion: 'v0.1.18',
  bin: mimoBinary()
}));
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
    Menu.setApplicationMenu(null);
    createWindow();
    app.on('activate', () => { if (BrowserWindow.getAllWindows().length === 0) createWindow(); });
  });
}
app.on('window-all-closed', () => { stopPty(); if (process.platform !== 'darwin') app.quit(); });
app.on('before-quit', () => stopPty());
