// @vitest-environment node
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import type { IncomingMessage, ServerResponse } from 'node:http';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { afterAll, beforeAll, describe, expect, it } from 'vitest';
import { sounds } from '../vite.config';

let root: string;
let dir: string;

beforeAll(() => {
  root = mkdtempSync(join(tmpdir(), 'sounds-'));
  dir = join(root, 'sounds');
  mkdirSync(join(dir, '2'), { recursive: true });
  writeFileSync(join(dir, '2', 'peng.mp3'), 'mp3');
  writeFileSync(join(dir, 'dapai.wav'), 'wav');
  writeFileSync(join(dir, 'dapai.mp3'), 'mp3');
  writeFileSync(join(dir, 'credits.txt'), 'こえ: A\nこえ: B\n');
  writeFileSync(join(root, 'secret.wav'), 'secret');
});

afterAll(() => rmSync(root, { recursive: true, force: true }));

function get(url: string, from: string | undefined = dir) {
  return new Promise<{ status: number; type?: string; body: string }>((resolve) => {
    const headers: Record<string, string> = {};
    const res = {
      statusCode: 200,
      setHeader: (name: string, value: string) => (headers[name] = value),
      end(data?: Buffer | string) {
        resolve({ status: this.statusCode, type: headers['Content-Type'], body: String(data ?? '') });
      },
    };
    sounds(from)({ url } as IncomingMessage, res as unknown as ServerResponse);
  });
}

describe('sounds', () => {
  it('serves the file of a seat with its type', async () => {
    expect(await get('/2/peng')).toEqual({ status: 200, type: 'audio/mpeg', body: 'mp3' });
  });

  it('takes wav before mp3', async () => {
    expect(await get('/dapai')).toEqual({ status: 200, type: 'audio/wav', body: 'wav' });
  });

  it.each(['/2/chi', '/4/peng', '/gong', '/secret', '/../secret', '/0/../../secret', '/credits.txt'])(
    'answers 404 to %s',
    async (url) => {
      expect((await get(url)).status).toBe(404);
    },
  );

  it('serves nothing without a directory', async () => {
    for (const url of ['/2/peng', '/dapai', '/credits']) expect((await get(url, '')).status).toBe(404);
  });

  it('serves the credits as text', async () => {
    expect(await get('/credits')).toEqual({ status: 200, type: 'text/plain; charset=utf-8', body: 'こえ: A\nこえ: B\n' });
  });
});
