// Device storage (localStorage only, no cookies): edit tokens and unsent drafts.
// Both are strictly necessary for the function the user requested (§ 25 (2) TDDDG).

const TOKENS_KEY = "bahnstory.tokens";
const DRAFT_PREFIX = "bahnstory.draft.";

function read<T>(key: string, fallback: T): T {
  try {
    const raw = localStorage.getItem(key);
    return raw ? (JSON.parse(raw) as T) : fallback;
  } catch {
    return fallback;
  }
}

function write(key: string, value: unknown) {
  try {
    localStorage.setItem(key, JSON.stringify(value));
  } catch {
    // storage full or disabled: editing from this device will not be possible
  }
}

function remove(key: string) {
  try {
    localStorage.removeItem(key);
  } catch {
    // ignore
  }
}

export const editTokens = {
  get(id: string): string | null {
    return read<Record<string, string>>(TOKENS_KEY, {})[id] ?? null;
  },
  set(id: string, token: string) {
    write(TOKENS_KEY, { ...read<Record<string, string>>(TOKENS_KEY, {}), [id]: token });
  },
  remove(id: string) {
    const all = read<Record<string, string>>(TOKENS_KEY, {});
    delete all[id];
    write(TOKENS_KEY, all);
  },
};

export interface Draft<T> {
  savedAt: number;
  value: T;
}

export const drafts = {
  get<T>(name: string): Draft<T> | null {
    return read<Draft<T> | null>(DRAFT_PREFIX + name, null);
  },
  set<T>(name: string, value: T) {
    write(DRAFT_PREFIX + name, { savedAt: Date.now(), value } satisfies Draft<T>);
  },
  clear(name: string) {
    remove(DRAFT_PREFIX + name);
  },
};
