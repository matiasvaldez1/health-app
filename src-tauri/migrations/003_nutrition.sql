-- One weekly menu per Monday; revision guards against two windows overwriting each other.
CREATE TABLE IF NOT EXISTS menus (
    monday TEXT PRIMARY KEY,
    revision INTEGER NOT NULL,
    payload TEXT NOT NULL CHECK (json_valid(payload))
);
