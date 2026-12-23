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
    const match = /^([mps][0-9]|z[1-7]|pai)\.([a-z]+)$/.exec(name);
    if (match?.[2] !== ext) return notFound();
    readFile(join(dir, name), (error, data) => {
      if (error) return notFound();
      res.setHeader('Content-Type', TYPES[ext]);
      res.end(data);
    });
  };
}

const serveTiles: Plugin = {
  name: 'tiles',
  configureServer(server) {
    server.middlewares.use('/tiles', tiles());
  },
  configurePreviewServer(server) {
    server.middlewares.use('/tiles', tiles());
  },
};

export default defineConfig({
  plugins: [serveTiles],
  test: {
    environment: 'happy-dom',
  },
});
