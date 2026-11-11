-- Contexto de identidade: a conta (uma ativa por instância, RN-01) e os códigos de recuperação do 2FA.
CREATE TABLE accounts (
    id uuid PRIMARY KEY,
    name text NOT NULL CHECK (char_length(name) BETWEEN 1 AND 80),
    email text CHECK (email = lower(email)),
    password_hash text,
    time_zone text NOT NULL DEFAULT 'America/Sao_Paulo',
    session_idle_minutes smallint NOT NULL DEFAULT 5 CHECK (session_idle_minutes IN (5, 15, 30, 60)),
    target_exam_name text CHECK (char_length(target_exam_name) BETWEEN 1 AND 80),
    target_date date,
    CHECK ((target_exam_name IS NULL) = (target_date IS NULL)),
    totp_secret_enc bytea,
    totp_pending_secret_enc bytea,
    totp_confirmed_at timestamptz,
    totp_last_step bigint,
    deleted_at timestamptz,
    created_at timestamptz NOT NULL,
    updated_at timestamptz NOT NULL
);

CREATE UNIQUE INDEX accounts_single_active ON accounts ((true)) WHERE deleted_at IS NULL;
CREATE UNIQUE INDEX accounts_email_active ON accounts (email) WHERE deleted_at IS NULL;

CREATE TRIGGER accounts_set_updated_at BEFORE UPDATE ON accounts
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TABLE recovery_codes (
    id uuid PRIMARY KEY,
    account_id uuid NOT NULL REFERENCES accounts (id) ON DELETE CASCADE,
    code_hash bytea NOT NULL,
    used_at timestamptz,
    created_at timestamptz NOT NULL,
    updated_at timestamptz NOT NULL
);

CREATE INDEX recovery_codes_account_id ON recovery_codes (account_id);

CREATE TRIGGER recovery_codes_set_updated_at BEFORE UPDATE ON recovery_codes
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();
