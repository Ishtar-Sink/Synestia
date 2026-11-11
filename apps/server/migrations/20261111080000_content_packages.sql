-- Contexto de conteúdo: o pacote importado (uma versão por chave, CB-05) e a mídia dele.
CREATE TABLE content_packages (
    id uuid PRIMARY KEY,
    package_key text NOT NULL,
    version text NOT NULL,
    schema_version text NOT NULL,
    title text NOT NULL,
    license text NOT NULL,
    source text NOT NULL,
    imported_at timestamptz NOT NULL,
    created_at timestamptz NOT NULL,
    updated_at timestamptz NOT NULL,
    UNIQUE (package_key, version)
);

CREATE TRIGGER content_packages_set_updated_at BEFORE UPDATE ON content_packages
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TABLE media_assets (
    id uuid PRIMARY KEY,
    package_id uuid NOT NULL REFERENCES content_packages (id),
    package_path text NOT NULL,
    stored_name text NOT NULL UNIQUE,
    content_type text NOT NULL CHECK (content_type IN ('image/webp', 'image/avif')),
    byte_size integer NOT NULL CHECK (byte_size > 0),
    created_at timestamptz NOT NULL,
    updated_at timestamptz NOT NULL,
    UNIQUE (package_id, package_path)
);

CREATE INDEX media_assets_package_id ON media_assets (package_id);

CREATE TRIGGER media_assets_set_updated_at BEFORE UPDATE ON media_assets
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();
