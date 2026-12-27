-- Sections of the orchestra. `other` covers keyboards, harp, voice…
CREATE TYPE instrument_category AS ENUM (
  'strings', 'woodwinds', 'brass', 'percussion', 'other'
);

-- Instruments members can play, managed by Bureau.
CREATE TABLE instruments (
  id SERIAL PRIMARY KEY,
  name VARCHAR(64) NOT NULL UNIQUE,
  category instrument_category NOT NULL
);

-- Starting list, which Bureau can then change.
INSERT INTO instruments (name, category) VALUES
  ('Violon', 'strings'),
  ('Alto', 'strings'),
  ('Violoncelle', 'strings'),
  ('Contrebasse', 'strings'),
  ('Flûte', 'woodwinds'),
  ('Piccolo', 'woodwinds'),
  ('Hautbois', 'woodwinds'),
  ('Cor Anglais', 'woodwinds'),
  ('Clarinette', 'woodwinds'),
  ('Clarinette Basse', 'woodwinds'),
  ('Basson', 'woodwinds'),
  ('Saxophone Soprano', 'woodwinds'),
  ('Saxophone Alto', 'woodwinds'),
  ('Saxophone Ténor', 'woodwinds'),
  ('Saxophone Baryton', 'woodwinds'),
  ('Cor', 'brass'),
  ('Trompette', 'brass'),
  ('Trombone', 'brass'),
  ('Tuba', 'brass'),
  ('Euphonium', 'brass'),
  ('Percussions', 'percussion'),
  ('Batterie', 'percussion'),
  ('Guitare Électrique', 'other'),
  ('Basse Électrique', 'other'),
  ('Piano', 'other'),
  ('Voix', 'other');
