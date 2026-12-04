-- Migration um profiles zu erweitern

ALTER TABLE public.profiles
    ADD COLUMN beans INTEGER NOT NULL DEFAULT 0, --platzhalter
    ADD COLUMN level INTEGER NOT NULL DEFAULT 1, --platzhalter
    ADD COLUMN birth_date DATE;
