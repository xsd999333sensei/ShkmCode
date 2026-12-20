const { contextBridge, ipcRenderer } = require('electron');

function subscribe(channel, cb) {
  if (typeof cb !== 'function') return () => {};
  const handler = (_evt, payload) => cb(payload);
  ipcRenderer.on(channel, handler);
  return () => ipcRenderer.removeListener(channel, handler);
}

contextBridge.exposeInMainWorld('mimoDesktop', {
  pty: {
    start: (cwd) => ipcRenderer.invoke('pty:start', cwd),
    write: (data) => ipcRenderer.invoke('pty:write', data),
    resize: (cols, rows) => ipcRenderer.invoke('pty:resize', cols, rows),
    stop: () => ipcRenderer.invoke('pty:stop'),
    onData: (cb) => subscribe('pty:data', cb),
    onExit: (cb) => subscribe('pty:exit', cb)
  },
  pickFolder: () => ipcRenderer.invoke('dialog:pickFolder'),
  appInfo: () => ipcRenderer.invoke('app:info'),
  openExternal: (url) => ipcRenderer.invoke('app:openExternal', url),
  window: {
    minimize: () => ipcRenderer.invoke('win:minimize'),
    toggleMaximize: () => ipcRenderer.invoke('win:toggleMaximize'),
    close: () => ipcRenderer.invoke('win:close'),
    onMaximized: (cb) => subscribe('win:maximized', cb)
  }
});
