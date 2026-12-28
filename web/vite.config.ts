/// <reference types="vitest/config" />
import { existsSync, readFile } from 'node:fs';
import type { IncomingMessage, ServerResponse } from 'node:http';
import { join } from 'node:path';
import { defineConfig, type Plugin } from 'vite';

const TYPES: Record<string, string> = {
  png: 'image/png',
  jpg: 'image/jpeg',
  jpeg: 'image/jpeg',
  gif: 'image/gif',
  svg: 'image/svg+xml',
  webp: 'image/webp',
  avif: 'image/avif',
};

// TILES_DIR の外を読まないように、パスをつながず、牌の名前に一致するものだけを返す
function tiles(dir = process.env.TILES_DIR) {
  return (req: IncomingMessage, res: ServerResponse) => {
    const notFound = () => {
      res.statusCode = 404;
      res.end();
    };
    const ext = dir && Object.keys(TYPES).find((e) => existsSync(join(dir, `m1.${e}`)));
    if (!ext) return notFound();
    const name = (req.url ?? '').split('?')[0].slice(1);
    if (name === 'ext') return void res.end(ext);
    const match = /^([mps]\d|z[1-7]|pai)\.([a-z]+)$/.exec(name);
    if (match?.[2] !== ext) return notFound();
    readFile(join(dir, name), (error, data) => {
      if (error) return notFound();
      res.setHeader('Content-Type', TYPES[ext]);
      res.end(data);
    });
  };
}

const AUDIO_TYPES: Record<string, string> = {
  wav: 'audio/wav',
  mp3: 'audio/mpeg',
  m4a: 'audio/mp4',
};

// SOUNDS_DIR の外を読まないように、決まった名前だけを返す
export function sounds(dir = process.env.SOUNDS_DIR) {
  return (req: IncomingMessage, res: ServerResponse) => {
    const notFound = () => {
      res.statusCode = 404;
      res.end();
    };
    const send = (path: string, type: string) =>
      readFile(path, (error, data) => {
        if (error) return notFound();
        res.setHeader('Content-Type', type);
        res.end(data);
      });
    const name = (req.url ?? '').split('?')[0].slice(1);
    if (!dir) return notFound();
    if (name === 'credits') return void send(join(dir, 'credits.txt'), 'text/plain; charset=utf-8');
    if (!/^([0-3]\/(chi|peng|gang|lizhi|rong|zimo)|dapai|gong)$/.test(name)) return notFound();
    const ext = Object.keys(AUDIO_TYPES).find((e) => existsSync(join(dir, `${name}.${e}`)));
    if (!ext) return notFound();
    send(join(dir, `${name}.${ext}`), AUDIO_TYPES[ext]);
  };
}

const serveFiles: Plugin = {
  name: 'local-files',
  configureServer(server) {
    server.middlewares.use('/tiles', tiles());
    server.middlewares.use('/sounds', sounds());
  },
  configurePreviewServer(server) {
    server.middlewares.use('/tiles', tiles());
    server.middlewares.use('/sounds', sounds());
  },
};

export default defineConfig({
  input: ['index.html', 'rule.html', 'cpu.html'],
  plugins: [serveFiles],
  server: { port: 5180, strictPort: true },
  test: {
    environment: 'happy-dom',
  },
});
