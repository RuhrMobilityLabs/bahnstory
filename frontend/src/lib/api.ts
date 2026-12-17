// Thin fetch wrapper for the bahnstory API (same origin, no cookies). Reference: docs/api.md.

import type {
  CaptchaSolution,
  Challenge,
  Filter,
  FlagReason,
  Kind,
  ModerationItem,
  Page,
  PublicConfig,
  Refund,
  Stats,
  Story,
  StoryInput,
} from "./types";

export class ApiError extends Error {
  readonly status: number;
  readonly code: string;
  readonly field?: string;

  constructor(status: number, code: string, message: string, field?: string) {
    super(message);
    this.status = status;
    this.code = code;
    this.field = field;
  }
}

async function request<T>(method: string, path: string, body?: unknown, headers: Record<string, string> = {}): Promise<T> {
  let response: Response;
  try {
    response = await fetch(`/api${path}`, {
      method,
      headers: { Accept: "application/json", ...(body !== undefined ? { "Content-Type": "application/json" } : {}), ...headers },
      body: body !== undefined ? JSON.stringify(body) : undefined,
      credentials: "omit",
      cache: "no-store",
    });
  } catch {
    throw new ApiError(0, "network", "");
  }
  if (response.status === 204) return undefined as T;
  let data: unknown = null;
  try {
    data = await response.json();
  } catch {
    // non-JSON (e.g. proxy error page)
  }
  if (!response.ok) {
    const err = (data ?? {}) as { error?: string; message?: string; field?: string };
    throw new ApiError(response.status, err.error ?? "http_" + response.status, err.message ?? "", err.field);
  }
  return data as T;
}

/** Query string for filters (empty values are left out). */
export function filterQuery(filter: Filter, extra: Record<string, string | null | undefined> = {}): string {
  const search = new URLSearchParams();
  for (const [key, value] of Object.entries({ ...filter, ...extra })) {
    if (value && value.trim()) search.set(key, value.trim());
  }
  const qs = search.toString();
  return qs ? `?${qs}` : "";
}

const story = (id: string) => `/stories/${encodeURIComponent(id)}`;
const admin = (token: string) => ({ Authorization: `Bearer ${token}` });

export const api = {
  config: () => request<PublicConfig>("GET", "/config"),
  challenge: () => request<Challenge>("GET", "/challenge"),
  stats: (filter: Filter = {}) => request<Stats>("GET", `/stats${filterQuery(filter)}`),
  places: (q: string) => request<string[]>("GET", `/places?q=${encodeURIComponent(q)}`),
  /** URL of the PDF report (a plain download link). */
  reportUrl: (filter: Filter = {}) => `/api/report.pdf${filterQuery(filter)}`,
  /** URL of the raw data export (all matching stories, uncut). */
  exportUrl: (format: "csv" | "json", filter: Filter = {}) => `/api/export.${format}${filterQuery(filter)}`,

  list(params: Filter & { kind?: Kind | ""; q?: string; cursor?: string | null; limit?: number }) {
    const { kind, q, cursor, limit, ...filter } = params;
    return request<Page>(
      "GET",
      `/stories${filterQuery(filter, { kind, q, cursor, limit: limit ? String(limit) : undefined })}`,
    );
  },

  get: (id: string) => request<Story>("GET", story(id)),

  create: (input: StoryInput, captcha: CaptchaSolution, website: string) =>
    request<{ story: Story; edit_token: string }>("POST", "/stories", { story: input, captcha, website }),

  update: (id: string, input: StoryInput, token: string) =>
    request<Story>("PUT", story(id), { story: input }, { "X-Edit-Token": token }),

  remove: (id: string, token: string) => request<void>("DELETE", story(id), undefined, { "X-Edit-Token": token }),

  setRefund: (id: string, refund: Refund | null, token: string) =>
    request<Story>("PATCH", `${story(id)}/refund`, { refund }, { "X-Edit-Token": token }),

  checkToken: (id: string, token: string) =>
    request<void>("POST", `${story(id)}/token-check`, undefined, { "X-Edit-Token": token }),

  flag: (id: string, reason: FlagReason, note: string, captcha: CaptchaSolution) =>
    request<{ ok: true }>("POST", `${story(id)}/flag`, { reason, note, captcha }),

  admin: {
    list: (token: string, filter: "flagged" | "hidden") =>
      request<ModerationItem[]>("GET", `/admin/stories?filter=${filter}`, undefined, admin(token)),
    hide: (token: string, id: string) => request<void>("POST", `/admin${story(id)}/hide`, undefined, admin(token)),
    unhide: (token: string, id: string) => request<void>("POST", `/admin${story(id)}/unhide`, undefined, admin(token)),
    remove: (token: string, id: string) => request<void>("DELETE", `/admin${story(id)}`, undefined, admin(token)),
  },
};
