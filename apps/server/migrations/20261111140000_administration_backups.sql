-- Contexto de administração: o registro de cada backup concluído (RF-65, RN-17).
CREATE TABLE administration_backups (
    id uuid PRIMARY KEY,
    file_name text NOT NULL CHECK (length(file_name) BETWEEN 1 AND 255),
    size_bytes bigint NOT NULL CHECK (size_bytes > 0),
    finished_at timestamptz NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX administration_backups_finished_at_idx ON administration_backups (finished_at DESC);

CREATE TRIGGER administration_backups_set_updated_at BEFORE UPDATE ON administration_backups
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();
