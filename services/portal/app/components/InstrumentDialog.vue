<script setup lang="ts">
import { useForm } from "vee-validate";
import { z } from "zod";
import type { Instrument, InstrumentCategory } from "#hey-api/types.gen";

const toast = useToast();
const formId = useId();

const { allInstruments, refresh } = useInstruments();

const zInstrumentForm = z.object({
  name: z
    .string({ error: "Champ requis" })
    .trim()
    .min(1, "Champ requis")
    .max(64, "64 caractères maximum"),
  category: z.enum(
    instrumentCategories.map(({ value }) => value),
    { error: "Champ requis" },
  ),
});

const { handleSubmit, resetForm, defineField, errors, isSubmitting } = useForm({
  validationSchema: toTypedSchema(zInstrumentForm),
});

// A required field must not show its error when the dialog is closed (the
// blur would move the buttons under the cursor).
const [name, nameProps] = defineField("name", { validateOnBlur: false });
const [category] = defineField("category");

const shown = ref(false);
const editedId = ref<number | null>(null);
const saveError = ref<string | null>(null);

/**
 * Open the dialog to edit `instrument`, or to create a new one if omitted,
 * in the section `prefillCategory`.
 */
const open = (
  instrument?: Instrument,
  prefillCategory?: InstrumentCategory,
) => {
  saveError.value = null;
  editedId.value = instrument?.id ?? null;
  resetForm({
    values: {
      name: instrument?.name ?? "",
      category: instrument?.category ?? prefillCategory,
    },
  });
  shown.value = true;
};

defineExpose({ open });

const submit = handleSubmit((values) => {
  const onResponseError = onResponseErrorHandler(
    "instrument",
    false,
    (errorMsg) => {
      saveError.value = errorMsg;
    },
  );

  const id = editedId.value;
  const promise: Promise<Instrument> =
    id !== null
      ? putInstrument({
          composable: "$fetch",
          body: { id, ...values },
          onResponseError,
        }).then(() => ({ id, ...values }))
      : postInstrument({
          composable: "$fetch",
          body: values,
          onResponseError,
        });

  return promise.then((saved) => {
    if (allInstruments.value) {
      allInstruments.value =
        id !== null
          ? allInstruments.value.map((i) => (i.id === id ? saved : i))
          : [...allInstruments.value, saved];
    }
    shown.value = false;
    toast.add({ title: "Instrument enregistré avec succès", color: "success" });
  });
});

/** Ask for confirmation, then delete the edited instrument. */
const removeEdited = () => {
  const instrument = allInstruments.value?.find((i) => i.id === editedId.value);
  if (!instrument) return;
  confirmDialog(
    "Confirmer la suppression",
    `Êtes-vous sûr de vouloir supprimer « ${instrument.name} » ?`,
  ).then((confirmed) => {
    if (!confirmed) return;
    deleteInstrumentByInstrumentId({
      composable: "$fetch",
      path: { instrument_id: instrument.id },
      onResponseError: onResponseErrorHandler(
        "instrument",
        false,
        (errorMsg) => {
          toast.add({ title: errorMsg, color: "error" });
          refresh();
        },
      ),
    }).then(() => {
      if (allInstruments.value) {
        allInstruments.value = allInstruments.value.filter(
          (i) => i.id !== instrument.id,
        );
      }
      shown.value = false;
      toast.add({ title: "Instrument supprimé avec succès", color: "success" });
    });
  });
};
</script>

<template>
  <UModal
    v-model:open="shown"
    :title="editedId === null ? 'Nouvel instrument' : 'Modifier l’instrument'"
    description="Proposé aux membres pour indiquer ce qu’ils jouent."
  >
    <template #body>
      <form :id="formId" class="flex flex-col gap-4" @submit.prevent="submit">
        <UFormField label="Nom" :error="errors.name">
          <UInput
            v-model="name"
            v-bind="nameProps"
            autofocus
            placeholder="Clarinette"
            class="w-full"
          />
        </UFormField>
        <UFormField label="Pupitre" :error="errors.category">
          <USelect
            v-model="category"
            :items="instrumentCategories"
            placeholder="Choisir un pupitre"
            class="w-full"
          />
        </UFormField>
        <p v-if="saveError" class="text-sm text-error">{{ saveError }}</p>
      </form>
    </template>

    <template #footer>
      <div class="flex w-full items-center gap-2">
        <UButton
          v-if="editedId !== null"
          label="Supprimer"
          icon="i-lucide-trash-2"
          color="error"
          variant="ghost"
          @click="removeEdited()"
        />
        <UButton
          class="ms-auto"
          label="Annuler"
          color="neutral"
          variant="ghost"
          @click="shown = false"
        />
        <UButton
          label="Enregistrer"
          type="submit"
          :form="formId"
          :loading="isSubmitting"
        />
      </div>
    </template>
  </UModal>
</template>
