const { contextBridge, ipcRenderer } = require('electron');

function subscribe(channel, handler) {
  const wrapped = (_event, payload) => handler(payload);
  ipcRenderer.on(channel, wrapped);
  return () => ipcRenderer.removeListener(channel, wrapped);
}

contextBridge.exposeInMainWorld('shkm', {
  appInfo: () => ipcRenderer.invoke('app:info'),
  window: {
    minimize: () => ipcRenderer.invoke('win:minimize'),
    toggleMaximize: () => ipcRenderer.invoke('win:toggleMaximize'),
    close: () => ipcRenderer.invoke('win:close'),
    isMaximized: () => ipcRenderer.invoke('win:isMaximized'),
    onMaximized: (cb) => subscribe('win:maximized', cb)
  },
  pickFolder: () => ipcRenderer.invoke('dialog:pickFolder'),
  openExternal: (url) => ipcRenderer.invoke('app:openExternal', url),

  pi: {
    start: (cwd, sessionId) => ipcRenderer.invoke('pi:start', cwd, sessionId),
    send: (payload) => ipcRenderer.invoke('pi:send', payload),
    stop: () => ipcRenderer.invoke('pi:stop'),
    status: () => ipcRenderer.invoke('pi:status'),
    openConfigDir: () => ipcRenderer.invoke('pi:openConfigDir'),
    onRecord: (cb) => subscribe('pi:record', cb),
    onExit: (cb) => subscribe('pi:exit', cb),
    onStderr: (cb) => subscribe('pi:stderr', cb)
  },

  files: {
    list: (root, rel) => ipcRenderer.invoke('files:list', { root, rel }),
    read: (root, rel) => ipcRenderer.invoke('files:read', { root, rel }),
    write: (root, rel, content) => ipcRenderer.invoke('files:write', { root, rel, content })
  },

  shell: {
    run: (cwd, command, id) => ipcRenderer.invoke('shell:run', { cwd, command, id }),
    kill: (id) => ipcRenderer.invoke('shell:kill', id),
    onOutput: (cb) => subscribe('shell:output', cb),
    onExit: (cb) => subscribe('shell:exit', cb)
  }
});
