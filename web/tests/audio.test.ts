import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { loadAudio, loadCredits } from '../src/audio';

const started: string[] = [];
let state: AudioContextState;
let resume: () => Promise<void>;

function context(): AudioContext {
  return {
    get state() {
      return state;
    },
    destination: {},
    resume,
    decodeAudioData: async (data: ArrayBuffer) => {
      const name = new TextDecoder().decode(data);
      if (name === '/sounds/1/chi') throw new Error('broken');
      return name;
    },
    createBufferSource: () => {
      const source = {
        buffer: '',
        connect: () => {},
        start: () => started.push(source.buffer),
      };
      return source;
    },
  } as unknown as AudioContext;
}

const found = ['/sounds/0/peng', '/sounds/1/chi', '/sounds/dapai'];

beforeEach(() => {
  started.length = 0;
  state = 'running';
  resume = vi.fn(async () => {});
  vi.stubGlobal('fetch', async (url: string) =>
    found.includes(url) ? new Response(url) : new Response('', { status: 404 }),
  );
});

afterEach(() => vi.unstubAllGlobals());

/** 読み込みを始めて、終わるまで待つ。 */
async function load(create: () => AudioContext) {
  const audio = loadAudio(create);
  await new Promise((resolve) => setTimeout(resolve, 0));
  return audio;
}

describe('loadAudio', () => {
  it('returns before the files arrive, and plays them once they do', async () => {
    let arrive = () => {};
    const arrived = new Promise<void>((resolve) => (arrive = resolve));
    vi.stubGlobal('fetch', async (url: string) => {
      await arrived;
      return new Response(url);
    });
    const audio = loadAudio(context);
    audio('dapai');
    expect(started).toEqual([]);
    arrive();
    await new Promise((resolve) => setTimeout(resolve, 0));
    audio('dapai');
    expect(started).toEqual(['/sounds/dapai']);
  });

  it('plays only the sounds that could be read', async () => {
    const audio = await load(context);
    audio('0/peng');
    audio('dapai');
    audio('0/chi');
    audio('1/chi');
    expect(started).toEqual(['/sounds/0/peng', '/sounds/dapai']);
  });

  it('stays silent without an AudioContext', async () => {
    const audio = await load(() => {
      throw new Error('no AudioContext');
    });
    expect(() => audio('dapai')).not.toThrow();
  });

  it('stays silent when the files cannot be fetched', async () => {
    vi.stubGlobal('fetch', async () => {
      throw new Error('offline');
    });
    const audio = await load(context);
    audio('dapai');
    expect(started).toEqual([]);
  });

  it.each(['pointerup', 'touchend', 'keydown'])('resumes a stopped context on %s', async (type) => {
    await load(context);
    state = 'suspended';
    window.dispatchEvent(new Event(type));
    expect(resume).toHaveBeenCalled();
  });

  it('drops a sound asked for while the context is stopped', async () => {
    const audio = await load(context);
    state = 'suspended';
    audio('dapai');
    state = 'running';
    expect(started).toEqual([]);
  });
});

describe('loadCredits', () => {
  it('reads the credits, or nothing', async () => {
    expect(await loadCredits()).toBe('');
    vi.stubGlobal('fetch', async () => new Response('こえ: A'));
    expect(await loadCredits()).toBe('こえ: A');
  });
});
