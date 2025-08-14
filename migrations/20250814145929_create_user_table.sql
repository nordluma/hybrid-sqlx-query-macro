-- Add migration script here
CREATE TABLE users (
    id TEXT NOT NULL PRIMARY KEY,
    name TEXT NOT NULL unique,
    city TEXT NOT NULL,
    country TEXT NOT NULL,
    phone_number TEXT NOT NULL
);
