-- Contexto de conteúdo: o catálogo do pacote, com fonte, ano, licença e procedência por item (RF-13).
CREATE TABLE themes (
    id uuid PRIMARY KEY,
    package_id uuid NOT NULL REFERENCES content_packages (id),
    item_key text NOT NULL,
    title text NOT NULL,
    position integer NOT NULL,
    created_at timestamptz NOT NULL,
    updated_at timestamptz NOT NULL,
    UNIQUE (package_id, item_key)
);

CREATE INDEX themes_package_id ON themes (package_id);

CREATE TRIGGER themes_set_updated_at BEFORE UPDATE ON themes
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TABLE topics (
    id uuid PRIMARY KEY,
    theme_id uuid NOT NULL REFERENCES themes (id),
    item_key text NOT NULL,
    title text NOT NULL,
    summary text,
    position integer NOT NULL,
    created_at timestamptz NOT NULL,
    updated_at timestamptz NOT NULL,
    UNIQUE (theme_id, item_key)
);

CREATE INDEX topics_theme_id ON topics (theme_id);

CREATE TRIGGER topics_set_updated_at BEFORE UPDATE ON topics
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TABLE lessons (
    id uuid PRIMARY KEY,
    topic_id uuid NOT NULL REFERENCES topics (id),
    item_key text NOT NULL,
    title text NOT NULL,
    blocks jsonb NOT NULL,
    block_count integer NOT NULL CHECK (block_count > 0),
    position integer NOT NULL,
    source text NOT NULL,
    year smallint,
    license text NOT NULL,
    provenance text NOT NULL CHECK (provenance IN ('authored', 'imported', 'ai_reviewed', 'ai_unreviewed')),
    created_at timestamptz NOT NULL,
    updated_at timestamptz NOT NULL,
    UNIQUE (topic_id, item_key)
);

CREATE INDEX lessons_topic_id ON lessons (topic_id);

CREATE TRIGGER lessons_set_updated_at BEFORE UPDATE ON lessons
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TABLE questions (
    id uuid PRIMARY KEY,
    topic_id uuid NOT NULL REFERENCES topics (id),
    item_key text NOT NULL,
    statement text NOT NULL,
    options jsonb NOT NULL CHECK (jsonb_array_length(options) = 5),
    answer text NOT NULL CHECK (answer IN ('A', 'B', 'C', 'D', 'E')),
    hints jsonb CHECK (hints IS NULL OR jsonb_array_length(hints) = 3),
    solution_lines jsonb NOT NULL,
    source text NOT NULL,
    year smallint,
    license text NOT NULL,
    provenance text NOT NULL CHECK (provenance IN ('authored', 'imported', 'ai_reviewed', 'ai_unreviewed')),
    created_at timestamptz NOT NULL,
    updated_at timestamptz NOT NULL,
    UNIQUE (topic_id, item_key)
);

CREATE INDEX questions_topic_id ON questions (topic_id);

CREATE TRIGGER questions_set_updated_at BEFORE UPDATE ON questions
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TABLE cards (
    id uuid PRIMARY KEY,
    topic_id uuid NOT NULL REFERENCES topics (id),
    item_key text NOT NULL,
    front text NOT NULL,
    back text NOT NULL,
    source text NOT NULL,
    year smallint,
    license text NOT NULL,
    provenance text NOT NULL CHECK (provenance IN ('authored', 'imported', 'ai_reviewed', 'ai_unreviewed')),
    created_at timestamptz NOT NULL,
    updated_at timestamptz NOT NULL,
    UNIQUE (topic_id, item_key)
);

CREATE INDEX cards_topic_id ON cards (topic_id);

CREATE TRIGGER cards_set_updated_at BEFORE UPDATE ON cards
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TABLE essay_prompts (
    id uuid PRIMARY KEY,
    package_id uuid NOT NULL REFERENCES content_packages (id),
    item_key text NOT NULL,
    title text NOT NULL,
    prompt text NOT NULL,
    support_texts jsonb,
    min_lines integer NOT NULL,
    max_lines integer NOT NULL,
    CHECK (min_lines <= max_lines),
    source text NOT NULL,
    year smallint,
    license text NOT NULL,
    provenance text NOT NULL CHECK (provenance IN ('authored', 'imported', 'ai_reviewed', 'ai_unreviewed')),
    created_at timestamptz NOT NULL,
    updated_at timestamptz NOT NULL,
    UNIQUE (package_id, item_key)
);

CREATE INDEX essay_prompts_package_id ON essay_prompts (package_id);

CREATE TRIGGER essay_prompts_set_updated_at BEFORE UPDATE ON essay_prompts
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TABLE mock_exams (
    id uuid PRIMARY KEY,
    package_id uuid NOT NULL REFERENCES content_packages (id),
    item_key text NOT NULL,
    title text NOT NULL,
    duration_minutes integer NOT NULL CHECK (duration_minutes > 0),
    area_weights jsonb NOT NULL,
    source text NOT NULL,
    year smallint,
    license text NOT NULL,
    provenance text NOT NULL CHECK (provenance IN ('authored', 'imported', 'ai_reviewed', 'ai_unreviewed')),
    created_at timestamptz NOT NULL,
    updated_at timestamptz NOT NULL,
    UNIQUE (package_id, item_key)
);

CREATE INDEX mock_exams_package_id ON mock_exams (package_id);

CREATE TRIGGER mock_exams_set_updated_at BEFORE UPDATE ON mock_exams
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TABLE mock_exam_questions (
    id uuid PRIMARY KEY,
    mock_exam_id uuid NOT NULL REFERENCES mock_exams (id),
    question_id uuid NOT NULL REFERENCES questions (id),
    position integer NOT NULL,
    area text NOT NULL,
    created_at timestamptz NOT NULL,
    updated_at timestamptz NOT NULL,
    UNIQUE (mock_exam_id, position)
);

CREATE INDEX mock_exam_questions_mock_exam_id ON mock_exam_questions (mock_exam_id);
CREATE INDEX mock_exam_questions_question_id ON mock_exam_questions (question_id);

CREATE TRIGGER mock_exam_questions_set_updated_at BEFORE UPDATE ON mock_exam_questions
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();
