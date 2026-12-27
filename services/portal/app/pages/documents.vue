<script setup lang="ts">
import type { Document, DocumentKind } from "#hey-api/types.gen";
import type DocumentDialogComponent from "~/components/DocumentDialog.vue";

definePageMeta({ middleware: "orga" });
useHead({ title: "Documents" });

const { canEdit } = useRoles();
const toast = useToast();
const route = useRoute();
const router = useRouter();

const { documents, updateVersions, status } = useDocuments();

/** Kept in the `kind` query parameter, so that it can be linked to. */
const kind = computed<DocumentKind>({
  get: () =>
    documentKinds.find(({ value }) => value === route.query.kind)?.value ??
    documentKinds[0]!.value,
  set: (value) => {
    selectedId.value = undefined;
    router.replace({ query: { ...route.query, kind: value } });
  },
});

const history = computed(() =>
  documents.value?.find((d) => d.kind === kind.value),
);
const versions = computed(() => history.value?.versions ?? []);
const draft = computed(() => versions.value.find((d) => !d.published_at));
const current = computed(() => versions.value.find((d) => d.published_at));

const selectedId = ref<number>();
const shown = computed(
  () =>
    versions.value.find((d) => d.id === selectedId.value) ?? versions.value[0],
);

const stateOf = (document: Document) => {
  if (!document.published_at) {
    return { label: "Brouillon", color: "warning" as const };
  }
  return document.id === current.value?.id
    ? { label: "En vigueur", color: "success" as const }
    : { label: "Remplacée", color: "neutral" as const };
};

const dateOf = (document: Document) =>
  document.published_at
    ? `Publiée le ${formatDay(document.published_at)}`
    : "Pas encore publiée";

const dialog =
  useTemplateRef<InstanceType<typeof DocumentDialogComponent>>(
    "documentDialog",
  );

const onResponseError = onResponseErrorHandler(
  "document",
  false,
  (errorMsg) => {
    toast.add({ title: errorMsg, color: "error" });
  },
);

const publish = async (document: Document) => {
  const confirmed = await confirmDialog(
    "Publier cette version",
    "Elle remplacera la version en vigueur et ne pourra plus être modifiée ni supprimée.",
  );
  if (!confirmed) return;
  const published = await postDocumentsByKindDraftPublish({
    composable: "$fetch",
    path: { kind: document.kind },
    onResponseError,
  });
  updateVersions(published.kind, (versions) =>
    versions.map((d) => (d.id === published.id ? published : d)),
  );
  toast.add({ title: "Version publiée avec succès", color: "success" });
};

const removeDraft = async (document: Document) => {
  const confirmed = await confirmDialog(
    "Confirmer la suppression",
    "Êtes-vous sûr de vouloir supprimer ce brouillon ?",
  );
  if (!confirmed) return;
  await deleteDocumentsByKindDraft({
    composable: "$fetch",
    path: { kind: document.kind },
    onResponseError,
  });
  updateVersions(document.kind, (versions) =>
    versions.filter((d) => d.id !== document.id),
  );
  toast.add({ title: "Brouillon supprimé avec succès", color: "success" });
};
</script>

<template>
  <div class="flex flex-col gap-6">
    <PageHeader
      title="Documents"
      description="Les textes que les membres lisent et acceptent en s’inscrivant à un semestre."
    >
      <template #actions>
        <UButton
          v-if="history?.editable && !draft"
          :label="current ? 'Rédiger une nouvelle version' : 'Rédiger le texte'"
          icon="i-lucide-plus"
          size="lg"
          :disabled="!canEdit"
          @click="dialog?.open(kind, current)"
        />
      </template>
    </PageHeader>

    <FilterChips v-model="kind" label="Document" :items="documentKinds" />

    <p v-if="kind === 'Privacy'" class="text-muted">
      Ce texte décrit ce que les services en ligne font des données : il est
      modifié avec leur code, pas depuis cette page.
    </p>

    <USkeleton v-if="status === 'pending'" class="h-80 rounded-lg" />
    <div
      v-else-if="shown"
      class="grid items-start gap-6 lg:grid-cols-[minmax(0,1fr)_minmax(0,18rem)]"
    >
      <article
        class="flex flex-col gap-6 rounded-lg border border-default bg-default p-6"
      >
        <header class="flex flex-col gap-3 border-b border-muted pb-5">
          <div class="flex flex-wrap items-center gap-3 text-sm text-muted">
            <UBadge
              v-bind="stateOf(shown)"
              variant="subtle"
              class="rounded-full"
            />
            Version {{ shown.version }} · {{ dateOf(shown) }}
          </div>
          <div v-if="!shown.published_at" class="flex flex-wrap gap-2">
            <UButton
              label="Publier"
              icon="i-lucide-send"
              @click="publish(shown)"
            />
            <UButton
              label="Modifier"
              icon="i-lucide-pencil"
              variant="outline"
              @click="dialog?.open(shown.kind, shown)"
            />
            <UButton
              label="Supprimer"
              icon="i-lucide-trash-2"
              color="error"
              variant="ghost"
              @click="removeDraft(shown)"
            />
          </div>
        </header>
        <MarkdownEditor :model-value="shown.body" read-only />
      </article>

      <ListCard>
        <ListRow
          v-for="version in versions"
          :key="version.id"
          :state="version.id === shown.id ? 'selected' : undefined"
          class="flex flex-col gap-1"
          @click="selectedId = version.id"
        >
          <span class="flex items-center justify-between gap-3">
            <span class="font-semibold text-highlighted">
              Version {{ version.version }}
            </span>
            <UBadge
              v-bind="stateOf(version)"
              variant="subtle"
              class="rounded-full"
            />
          </span>
          <span class="text-sm text-muted">{{ dateOf(version) }}</span>
        </ListRow>
      </ListCard>
    </div>
    <p
      v-else
      class="rounded-lg border border-default bg-default px-5 py-8 text-center text-muted"
    >
      Aucun texte pour l’instant.
    </p>

    <DocumentDialog
      ref="documentDialog"
      @saved="(draft) => (selectedId = draft.id)"
    />
  </div>
</template>
