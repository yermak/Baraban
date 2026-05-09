'use strict';

const { app, BrowserWindow, dialog } = require('electron');
const { spawn } = require('child_process');
const http = require('http');
const net = require('net');
const path = require('path');

let serverProcess = null;

function findFreePort() {
  return new Promise((resolve, reject) => {
    const srv = net.createServer();
    srv.listen(0, '127.0.0.1', () => {
      const port = srv.address().port;
      srv.close(() => resolve(port));
    });
    srv.on('error', reject);
  });
}

function serverBin() {
  const exe = process.platform === 'win32' ? 'server.exe' : 'server';
  if (app.isPackaged) {
    return path.join(process.resourcesPath, exe);
  }
  return path.join(__dirname, '..', 'bin', exe);
}

function serverCwd() {
  if (app.isPackaged) {
    return process.resourcesPath;
  }
  return path.join(__dirname, '..');
}

function startServer(port) {
  return new Promise((resolve, reject) => {
    serverProcess = spawn(serverBin(), ['-port', String(port)], {
      cwd: serverCwd(),
      windowsHide: true,
    });

    serverProcess.on('error', reject);
    serverProcess.stderr.on('data', (d) => console.error('[server]', d.toString().trimEnd()));

    const poll = (attempts) => {
      if (attempts > 50) {
        reject(new Error('Server did not start in time'));
        return;
      }
      const req = http.get(`http://127.0.0.1:${port}/`, () => resolve());
      req.on('error', () => setTimeout(() => poll(attempts + 1), 150));
      req.end();
    };

    setTimeout(() => poll(0), 150);
  });
}

function createWindow(port) {
  const win = new BrowserWindow({
    width: 1280,
    height: 860,
    minWidth: 800,
    minHeight: 600,
    title: 'Baraban',
    backgroundColor: '#060912',
    webPreferences: {
      nodeIntegration: false,
      contextIsolation: true,
    },
  });

  win.setMenuBarVisibility(false);
  win.loadURL(`http://127.0.0.1:${port}/`);
}

app.whenReady().then(async () => {
  try {
    const port = await findFreePort();
    await startServer(port);
    createWindow(port);
  } catch (err) {
    dialog.showErrorBox('Startup failed', String(err));
    app.quit();
  }
});

app.on('window-all-closed', () => {
  if (serverProcess) serverProcess.kill();
  app.quit();
});
