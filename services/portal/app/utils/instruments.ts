import type { Instrument, InstrumentCategory } from "#hey-api/types.gen";

const categoryLabels: Record<InstrumentCategory, string> = {
  Strings: "Cordes",
  Woodwinds: "Bois",
  Brass: "Cuivres",
  Percussion: "Percussions",
  Other: "Autres",
};

/** Sections of the orchestra, in the order they are shown. */
export const instrumentCategories = (
  Object.keys(categoryLabels) as InstrumentCategory[]
).map((value) => ({ value, label: categoryLabels[value] }));

export const compareInstruments = (a: Instrument, b: Instrument) =>
  a.name.localeCompare(b.name, "fr");
