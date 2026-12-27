import type { DocumentKind } from "#hey-api/types.gen";

export const documentKindLabels: Record<DocumentKind, string> = {
  Charter: "Charte",
  Photo: "Droit à l’image",
  Privacy: "Confidentialité",
};

/** Kinds of documents, in the order they are shown. */
export const documentKinds = (
  Object.keys(documentKindLabels) as DocumentKind[]
).map((value) => ({ value, label: documentKindLabels[value] }));
