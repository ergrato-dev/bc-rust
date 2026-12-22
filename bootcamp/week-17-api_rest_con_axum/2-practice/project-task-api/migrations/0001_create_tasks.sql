CREATE TABLE tasks (
    id          BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    title       TEXT        NOT NULL CHECK (char_length(title) BETWEEN 1 AND 200),
    description TEXT,
    completed   BOOLEAN     NOT NULL DEFAULT FALSE,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX idx_tasks_completed ON tasks (completed);

COMMENT ON TABLE  tasks             IS 'Tareas gestionadas por la API de la semana 17';
COMMENT ON COLUMN tasks.id          IS 'Identificador único, generado por la base de datos';
COMMENT ON COLUMN tasks.title       IS 'Título de la tarea: obligatorio, de 1 a 200 caracteres. Sin cifrar';
COMMENT ON COLUMN tasks.description IS 'Descripción libre; NULL si no se indicó. Sin cifrar';
COMMENT ON COLUMN tasks.completed   IS 'Estado: true si está completada, false si está pendiente';
COMMENT ON COLUMN tasks.created_at  IS 'Fecha y hora de creación, con zona horaria';
COMMENT ON COLUMN tasks.updated_at  IS 'Fecha y hora de la última modificación, con zona horaria';
