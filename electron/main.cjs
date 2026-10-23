'use strict';

const { app, BrowserWindow, dialog } = require('electron');
const { spawn } = require('child_process');
const fs = require('fs');
const http = require('http');
const net = require('net');
const path = require('path');

let serverProcess = null;
let serverPort = null;

// Fixed port keeps the page origin stable, so localStorage (saved players
// and maps) survives restarts.
// ponytail: if the port is busy we fall back to a random one and that run
// starts with empty lists; move storage to the server if that ever matters.
const PREFERRED_PORT = 47615;

function findFreePort(port = PREFERRED_PORT) {
  return new Promise((resolve, reject) => {
    const srv = net.createServer();
    srv.listen(port, '127.0.0.1', () => {
      const bound = srv.address().port;
      srv.close(() => resolve(bound));
    });
    srv.on('error', (err) => (port ? findFreePort(0).then(resolve, reject) : reject(err)));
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

function pgDataPath() {
  if (!app.isPackaged) {
    return null; // server uses default (next to binary) in dev/portable
  }
  const dir = path.join(app.getPath('appData'), 'Baraban');
  fs.mkdirSync(dir, { recursive: true });
  return path.join(dir, 'pgdata');
}

function buildServerArgs(port) {
  const args = ['-port', String(port)];
  const data = pgDataPath();
  if (data) {
    args.push('-pgdata', data);
  }
  return args;
}

function startServer(port) {
  return new Promise((resolve, reject) => {
    const args = buildServerArgs(port);
    serverProcess = spawn(serverBin(), args, {
      cwd: serverCwd(),
      windowsHide: true,
    });

    serverProcess.on('error', reject);
    serverProcess.on('exit', (code, signal) => {
      console.error(`[server] exited code=${code} signal=${signal}`);
    });
    serverProcess.stderr.on('data', (d) => console.error('[server]', d.toString().trimEnd()));
    serverProcess.stdout.on('data', (d) => console.log('[server]', d.toString().trimEnd()));

    const poll = (attempts) => {
      if (attempts > 480) {
        reject(new Error('Server did not start in time'));
        return;
      }
      const req = http.get(`http://127.0.0.1:${port}/`, () => resolve());
      req.on('error', () => setTimeout(() => poll(attempts + 1), 250));
      req.end();
    };

    setTimeout(() => poll(0), 250);
  });
}

function requestShutdown(port) {
  return new Promise((resolve) => {
    const req = http.request({
      hostname: '127.0.0.1',
      port,
      path: '/api/shutdown',
      method: 'POST',
      timeout: 2000,
    }, (res) => {
      res.resume();
      res.on('end', resolve);
    });
    req.on('error', resolve);
    req.on('timeout', () => { req.destroy(); resolve(); });
    req.end();
  });
}

// Note: Node's child_process.kill('SIGTERM') on Windows is TerminateProcess —
// a force-kill, not a graceful signal. So we ask the server to shut itself
// down via HTTP, then wait for its 'exit' event. Only fall back to kill()
// if the server doesn't exit on its own within 5 s.
function shutdownServer() {
  return new Promise((resolve) => {
    if (!serverProcess || serverProcess.exitCode !== null) {
      resolve();
      return;
    }

    let resolved = false;
    const finish = () => {
      if (!resolved) {
        resolved = true;
        resolve();
      }
    };

    const timer = setTimeout(() => {
      try { serverProcess.kill(); } catch (e) { /* ignore */ }
      finish();
    }, 5000);

    serverProcess.once('exit', () => {
      clearTimeout(timer);
      finish();
    });

    if (serverPort) {
      requestShutdown(serverPort).catch(() => { /* ignore */ });
    } else {
      try { serverProcess.kill(); } catch (e) { /* ignore */ }
    }
  });
}

function createWindow(port) {
  const win = new BrowserWindow({
    width: 1280,
    height: 860,
    minWidth: 800,
    minHeight: 600,
    title: 'Baraban',
    icon: path.join(__dirname, '..', 'build', 'icon.ico'),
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
    serverPort = port;
    await startServer(port);
    createWindow(port);
  } catch (err) {
    dialog.showErrorBox('Startup failed', String(err));
    await shutdownServer();
    app.quit();
  }
});

app.on('window-all-closed', async () => {
  await shutdownServer();
  app.quit();
});
