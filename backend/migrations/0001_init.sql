-- bahnstory initial schema. See docs/plan/04-data-model-and-api.md

CREATE TABLE settings (
    key   TEXT PRIMARY KEY,
    value TEXT NOT NULL
);

CREATE TABLE stories (
    id                TEXT PRIMARY KEY,
    kind              TEXT NOT NULL CHECK (kind IN ('problem', 'positive')),
    created_at        TEXT NOT NULL,
    updated_at        TEXT,
    travel_date       TEXT NOT NULL,
    origin            TEXT NOT NULL,
    destination       TEXT NOT NULL,
    mode              TEXT NOT NULL,
    line              TEXT,
    planned_departure TEXT,
    planned_arrival   TEXT,
    actual_arrival    TEXT,
    planned_minutes   INTEGER,
    actual_minutes    INTEGER,
    delay_minutes     INTEGER,
    reasons           TEXT NOT NULL DEFAULT '[]',
    alternatives      TEXT NOT NULL DEFAULT '[]',
    cost_effect       TEXT,
    cost_amount_cents INTEGER,
    tags              TEXT NOT NULL DEFAULT '[]',
    comment           TEXT NOT NULL DEFAULT '',
    search_text       TEXT NOT NULL DEFAULT '',
    edit_token_hash   TEXT NOT NULL,
    flag_count        INTEGER NOT NULL DEFAULT 0,
    hidden            INTEGER NOT NULL DEFAULT 0
);

CREATE INDEX stories_feed ON stories (hidden, created_at DESC, id DESC);
CREATE INDEX stories_kind_feed ON stories (hidden, kind, created_at DESC, id DESC);

CREATE TABLE flags (
    story_id   TEXT NOT NULL REFERENCES stories (id) ON DELETE CASCADE,
    reporter   TEXT NOT NULL,
    reason     TEXT NOT NULL,
    note       TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL,
    PRIMARY KEY (story_id, reporter)
);

CREATE TABLE used_challenges (
    signature  TEXT PRIMARY KEY,
    expires_at INTEGER NOT NULL
);

-- Place suggestions: built-in list (builtin = 1) plus places used in stories.
CREATE TABLE places (
    name    TEXT PRIMARY KEY,
    folded  TEXT NOT NULL,
    builtin INTEGER NOT NULL DEFAULT 0,
    uses    INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX places_folded ON places (folded);
