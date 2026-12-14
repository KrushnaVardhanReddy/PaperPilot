import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import net from 'node:net';
import { fileURLToPath } from 'node:url';
import { spawn, type ChildProcess } from 'node:child_process';

const __dirname = path.dirname(fileURLToPath(import.meta.url));

// Absolute path to the compiled tauri desktop binary (Cargo workspace root target/debug/desktop)
const binaryPath = path.resolve(__dirname, '../../target/debug/desktop');

function resolveTauriDriverPath(): string {
  const candidates = [
    process.env.TAURI_DRIVER_PATH,
    '/tmp/e2e-tools/bin/tauri-driver',
    path.join(os.homedir(), '.cargo', 'bin', 'tauri-driver')
  ].filter((p): p is string => Boolean(p));

  for (const candidate of candidates) {
    if (fs.existsSync(candidate)) {
      return candidate;
    }
  }
  return 'tauri-driver';
}

let previewProcess: ChildProcess | undefined;

function checkPortReady(port: number, host: string): Promise<boolean> {
  return new Promise((resolve) => {
    const socket = new net.Socket();
    socket.setTimeout(400);
    socket.on('connect', () => {
      socket.destroy();
      resolve(true);
    });
    socket.on('timeout', () => {
      socket.destroy();
      resolve(false);
    });
    socket.on('error', () => {
      socket.destroy();
      resolve(false);
    });
    socket.connect(port, host);
  });
}

export const config: WebdriverIO.Config = {
  runner: 'local',
  specs: ['./test/specs/**/*.e2e.ts'],
  maxInstances: 1,

  onPrepare: async () => {
    // Start vite preview on port 1420 for devUrl embedded inside Tauri debug build
    console.log('[WDIO] Starting Vite preview on port 1420...');
    previewProcess = spawn('pnpm', ['preview', '--port', '1420', '--host', '127.0.0.1'], {
      cwd: __dirname,
      stdio: 'pipe',
      detached: false,
      env: {
        ...process.env,
        PATH: `/tmp/e2e-tools/bin:/home/krushna/.nvm/versions/node/v24.12.0/bin:${process.env.PATH || ''}`
      }
    });

    // Wait until port 1420 is ready
    const startTime = Date.now();
    while (Date.now() - startTime < 15000) {
      const isReady = await checkPortReady(1420, '127.0.0.1');
      if (isReady) {
        console.log('[WDIO] Vite preview server is ready on port 1420');
        break;
      }
      await new Promise((r) => setTimeout(r, 200));
    }
  },

  onComplete: async () => {
    if (previewProcess && !previewProcess.killed) {
      console.log('[WDIO] Stopping Vite preview server...');
      previewProcess.kill();
    }
  },

  services: [
    [
      '@wdio/tauri-service',
      {
        driverProvider: 'external',
        appBinaryPath: binaryPath,
        tauriDriverPath: resolveTauriDriverPath(),
        autoInstallTauriDriver: false,
        autoDownloadEdgeDriver: false,
        captureBackendLogs: true,
        captureFrontendLogs: false,
        logLevel: 'debug'
      }
    ]
  ],

  capabilities: [
    {
      browserName: 'tauri',
      'tauri:options': {
        application: binaryPath
      }
    }
  ],

  logLevel: 'info',
  bail: 0,
  waitforTimeout: 15000,
  connectionRetryTimeout: 90000,
  connectionRetryCount: 3,

  framework: 'mocha',
  reporters: ['spec'],

  mochaOpts: {
    ui: 'bdd',
    timeout: 300000
  }
};
