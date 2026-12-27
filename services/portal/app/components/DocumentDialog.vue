<script setup lang="ts">
import { useForm } from "vee-validate";
import { z } from "zod";
import type { Document, DocumentKind } from "#hey-api/types.gen";

const emit = defineEmits<{ saved: [draft: Document] }>();

const toast = useToast();
const formId = useId();

const { updateVersions } = useDocuments();

const zDocumentForm = z.object({
  body: z.string({ error: "Champ requis" }).trim().min(1, "Champ requis"),
});

const { handleSubmit, resetForm, defineField, errors, isSubmitting, meta } =
  useForm({
    validationSchema: toTypedSchema(zDocumentForm),
    initialValues: { body: "" },
  });

const [body] = defineField("body");
/** The editor needs a text, even empty. */
const bodyText = computed({
  get: () => body.value ?? "",
  set: (value) => {
    body.value = value;
  },
});

const shown = ref(false);
const kind = ref<DocumentKind>("Charter");
const saveError = ref<string | null>(null);

/** Open the dialog to write the draft of a kind, starting from `document`. */
const open = (draftKind: DocumentKind, document?: Document) => {
  saveError.value = null;
  kind.value = draftKind;
  resetForm({ values: { body: document?.body ?? "" } });
  shown.value = true;
};

defineExpose({ open });

/** Close the dialog, asking first if the text would be lost. */
const close = async () => {
  if (
    meta.value.dirty &&
    !(await confirmDialog(
      "Abandonner les modifications",
      "Le texte modifié depuis le dernier enregistrement sera perdu.",
    ))
  ) {
    return;
  }
  shown.value = false;
};

const submit = handleSubmit((values) =>
  putDocumentsByKindDraft({
    composable: "$fetch",
    path: { kind: kind.value },
    body: values,
    onResponseError: onResponseErrorHandler("document", false, (errorMsg) => {
      saveError.value = errorMsg;
    }),
  }).then((saved) => {
    // The draft is always the most recent version.
    updateVersions(saved.kind, (versions) => [
      saved,
      ...versions.filter((d) => d.id !== saved.id),
    ]);
    shown.value = false;
    toast.add({ title: "Brouillon enregistré avec succès", color: "success" });
    emit("saved", saved);
  }),
);
</script>

<template>
  <!-- Not dismissible: a click outside must not lose a long text. -->
  <UModal
    :open="shown"
    :title="`Brouillon : ${documentKindLabels[kind]}`"
    description="Les membres ne le voient pas avant sa publication."
    :dismissible="false"
    :ui="{ content: 'max-w-4xl' }"
    @update:open="close()"
  >
    <template #body>
      <form :id="formId" class="flex flex-col gap-4" @submit.prevent="submit">
        <UFormField label="Texte" :error="errors.body">
          <MarkdownEditor v-model="bodyText" />
        </UFormField>
        <p v-if="saveError" class="text-sm text-error">{{ saveError }}</p>
      </form>
    </template>

    <template #footer>
      <div class="flex w-full justify-end gap-2">
        <UButton
          label="Annuler"
          color="neutral"
          variant="ghost"
          @click="close()"
        />
        <UButton
          label="Enregistrer le brouillon"
          type="submit"
          :form="formId"
          :loading="isSubmitting"
        />
      </div>
    </template>
  </UModal>
</template>
