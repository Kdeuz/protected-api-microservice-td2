CREATE TABLE IF NOT EXISTS orders (
    id         BLOB PRIMARY KEY,
    pizza      TEXT NOT NULL,
    qty        INTEGER NOT NULL,
    status     TEXT NOT NULL DEFAULT 'pending',
    created_at TEXT NOT NULL
);
