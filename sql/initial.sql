/* 最初にPostgreSQLでこのSQLを実行してください */

CREATE TABLE vtel_sites (
    site_id VARCHAR(16) PRIMARY KEY,
    password VARCHAR(128) NOT NULL,
    period TIMESTAMP NOT NULL,
);

CREATE TABLE vtel_files (
    site_id VARCHAR(16) NOT NULL,
    filename TEXT NOT NULL,
    body BYTEA NOT NULL
);