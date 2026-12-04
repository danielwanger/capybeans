-- Migration, die die UUIDs in BIGINT-IDs umwandelt

ALTER TABLE public.calendar_events
    ADD COLUMN new_id BIGINT GENERATED ALWAYS AS IDENTITY;

ALTER TABLE public.habits
    ADD COLUMN new_id BIGINT GENERATED ALWAYS AS IDENTITY;

ALTER TABLE public.habits_entries
    ADD COLUMN new_id BIGINT GENERATED ALWAYS AS IDENTITY;

/* hier kein GENERATED ALWAYS AS IDENTITY, weil new_habit_id 
keine eigene ID ist, sondern auf habits.new_id verweist */
ALTER TABLE public.habits_entries
    ADD COLUMN new_habit_id BIGINT;

-- Spalte füllen
UPDATE public.habits_entries e -- Abkürzungen vermeiden extra Schreibarbeit
SET new_habit_id = h.new_id
FROM public.habits h 
WHERE e.habit_id = h.id;

/* erst jetzt die Spalte auf NOT NULL setzen, weil sie beim Anlegen noch 
leer war und erst durch das UPDATE gefüllt wurde */
ALTER TABLE public.habits_entries
    ALTER COLUMN new_habit_id SET NOT NULL;

-- alten Fremdschlüssel löschen, da er noch auf die UUID von habits zeigt
ALTER TABLE public.habits_entries
    DROP CONSTRAINT habits_entries_habit_id_user_id_fkey;

-- alte UUID-Spalte löschen und neue Spalte in id umbenennen
ALTER TABLE public.calendar_events DROP COLUMN id;
ALTER TABLE public.calendar_events RENAME COLUMN new_id TO id;

-- auch UNIQUE (id, user_id) löschen
ALTER TABLE public.habits DROP CONSTRAINT habits_id_user_id_key;
ALTER TABLE public.habits DROP COLUMN id;
ALTER TABLE public.habits RENAME COLUMN new_id TO id;

ALTER TABLE public.habits_entries DROP COLUMN id;
ALTER TABLE public.habits_entries DROP COLUMN habit_id;
ALTER TABLE public.habits_entries RENAME COLUMN new_id TO id;
ALTER TABLE public.habits_entries RENAME COLUMN new_habit_id TO habit_id;

-- neue id-Spalten wieder zu Primärschlüsseln machen
ALTER TABLE public.calendar_events ADD PRIMARY KEY (id);
ALTER TABLE public.habits ADD PRIMARY KEY (id);
ALTER TABLE public.habits_entries ADD PRIMARY KEY (id);

-- Eintrag in habits_entries muss zu Habit desselben Nutzers gehören
ALTER TABLE public.habits ADD UNIQUE (id, user_id);
ALTER TABLE public.habits_entries
    ADD FOREIGN KEY (habit_id, user_id)
    REFERENCES public.habits (id, user_id)
    ON DELETE CASCADE;

-- pro Habit nur ein Eintrag je Datum
ALTER TABLE public.habits_entries ADD UNIQUE (habit_id, entry_date);