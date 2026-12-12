-- v2: optional details (legs), refund status, filter keys, full-text search.
-- See docs/plan/10-v2-features.md.

ALTER TABLE stories ADD COLUMN details TEXT;
ALTER TABLE stories ADD COLUMN door_planned_minutes INTEGER;
ALTER TABLE stories ADD COLUMN door_actual_minutes INTEGER;
ALTER TABLE stories ADD COLUMN ride_planned_minutes INTEGER;
ALTER TABLE stories ADD COLUMN ride_actual_minutes INTEGER;
ALTER TABLE stories ADD COLUMN wait_planned_minutes INTEGER;
ALTER TABLE stories ADD COLUMN wait_actual_minutes INTEGER;
ALTER TABLE stories ADD COLUMN refund TEXT;

-- Normalised keys for filters and grouping; NULL = not yet computed (backfilled at startup).
ALTER TABLE stories ADD COLUMN origin_key TEXT;
ALTER TABLE stories ADD COLUMN destination_key TEXT;
ALTER TABLE stories ADD COLUMN line_keys TEXT NOT NULL DEFAULT '[]';

CREATE INDEX stories_travel_date ON stories (hidden, travel_date);
CREATE INDEX stories_origin_key ON stories (origin_key);
CREATE INDEX stories_destination_key ON stories (destination_key);

-- Full-text search over the folded search text (trigram = substring matching).
CREATE VIRTUAL TABLE stories_fts USING fts5(story_id UNINDEXED, body, tokenize = 'trigram');
INSERT INTO stories_fts (story_id, body) SELECT id, search_text FROM stories;

CREATE TRIGGER stories_fts_insert AFTER INSERT ON stories BEGIN
    INSERT INTO stories_fts (story_id, body) VALUES (new.id, new.search_text);
END;
CREATE TRIGGER stories_fts_update AFTER UPDATE OF search_text ON stories BEGIN
    DELETE FROM stories_fts WHERE story_id = old.id;
    INSERT INTO stories_fts (story_id, body) VALUES (new.id, new.search_text);
END;
CREATE TRIGGER stories_fts_delete AFTER DELETE ON stories BEGIN
    DELETE FROM stories_fts WHERE story_id = old.id;
END;

-- places.builtin: 0 = from stories only, 1 = built-in city list, 2 = imported stop list.
CREATE INDEX places_rank ON places (builtin, uses);
