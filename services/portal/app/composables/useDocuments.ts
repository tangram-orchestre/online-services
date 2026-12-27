import type { Document, DocumentKind } from "#hey-api/types.gen";

/**
 * Documents members answer with all their versions, shared by every page and
 * dialog (same async data key): `updateVersions` after a save updates them
 * everywhere.
 */
export const useDocuments = () => {
  const { data: documents, status } = getDocuments({
    composable: "useAsyncData",
    key: "getDocuments",
  });

  /** Replace the versions of a kind, which stay ordered most recent first. */
  const updateVersions = (
    kind: DocumentKind,
    update: (versions: Document[]) => Document[],
  ) => {
    if (!documents.value) return;
    documents.value = documents.value.map((d) =>
      d.kind === kind ? { ...d, versions: update(d.versions) } : d,
    );
  };

  return { documents, updateVersions, status };
};
