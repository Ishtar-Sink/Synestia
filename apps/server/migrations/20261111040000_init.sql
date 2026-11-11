-- Função dos gatilhos de updated_at. Cada tabela de entidade cria o seu gatilho:
-- CREATE TRIGGER <tabela>_set_updated_at BEFORE UPDATE ON <tabela>
--     FOR EACH ROW EXECUTE FUNCTION set_updated_at();
CREATE OR REPLACE FUNCTION set_updated_at() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    NEW.updated_at = now();
    RETURN NEW;
END
$$;
