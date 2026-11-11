-- Sessões em cookie (guardadas só pelo hash do token) e o bloqueio progressivo de tentativas.
CREATE TABLE sessions (
    id uuid PRIMARY KEY,
    account_id uuid NOT NULL REFERENCES accounts (id) ON DELETE CASCADE,
    token_hash bytea NOT NULL UNIQUE,
    user_agent text,
    totp_verified boolean NOT NULL,
    last_seen_at timestamptz NOT NULL,
    revoked_at timestamptz,
    created_at timestamptz NOT NULL,
    updated_at timestamptz NOT NULL
);

CREATE INDEX sessions_account_id ON sessions (account_id);

CREATE TRIGGER sessions_set_updated_at BEFORE UPDATE ON sessions
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TABLE auth_throttles (
    id uuid PRIMARY KEY,
    scope text NOT NULL CHECK (scope IN ('setup', 'login', 'totp')),
    key_hash bytea NOT NULL,
    failures integer NOT NULL DEFAULT 0 CHECK (failures >= 0),
    locked_until timestamptz,
    created_at timestamptz NOT NULL,
    updated_at timestamptz NOT NULL,
    UNIQUE (scope, key_hash)
);

CREATE TRIGGER auth_throttles_set_updated_at BEFORE UPDATE ON auth_throttles
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();
