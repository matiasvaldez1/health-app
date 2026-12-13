-- One daily log and one independent assessment per local calendar date.
CREATE TABLE IF NOT EXISTS plan_records (
    kind TEXT NOT NULL CHECK (kind IN ('day', 'checkup')),
    date TEXT NOT NULL,
    payload TEXT NOT NULL CHECK (json_valid(payload)),
    PRIMARY KEY (kind, date)
);
