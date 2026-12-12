-- Stories an operator has reviewed (unhidden) are no longer auto-hidden by new flags.
ALTER TABLE stories ADD COLUMN reviewed INTEGER NOT NULL DEFAULT 0;
