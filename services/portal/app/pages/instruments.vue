<script setup lang="ts">
import type InstrumentDialogComponent from "~/components/InstrumentDialog.vue";

definePageMeta({ middleware: "orga" });
useHead({ title: "Instruments" });

const { canEdit } = useRoles();
const { instruments, status } = useInstruments();

const sections = computed(() =>
  instrumentCategories.map((category) => ({
    ...category,
    instruments: instruments.value.filter((i) => i.category === category.value),
  })),
);

const dialog =
  useTemplateRef<InstanceType<typeof InstrumentDialogComponent>>(
    "instrumentDialog",
  );
</script>

<template>
  <div class="flex flex-col gap-6">
    <PageHeader
      title="Instruments"
      description="Les instruments que les membres peuvent indiquer jouer, par pupitre."
    >
      <template #actions>
        <UButton
          label="Ajouter un instrument"
          icon="i-lucide-plus"
          size="lg"
          :disabled="!canEdit"
          @click="dialog?.open()"
        />
      </template>
    </PageHeader>

    <USkeleton v-if="status === 'pending'" class="h-80 rounded-lg" />
    <div v-else class="grid items-start gap-6 md:grid-cols-2 xl:grid-cols-3">
      <section
        v-for="section in sections"
        :key="section.value"
        class="flex flex-col gap-3"
      >
        <div class="flex items-center justify-between gap-3">
          <h2 class="font-display text-xl font-bold text-highlighted">
            {{ section.label }}
          </h2>
          <UButton
            icon="i-lucide-plus"
            color="neutral"
            variant="ghost"
            :aria-label="`Ajouter un instrument : ${section.label}`"
            :disabled="!canEdit"
            @click="dialog?.open(undefined, section.value)"
          />
        </div>
        <ListCard
          :empty="section.instruments.length ? undefined : 'Aucun instrument'"
        >
          <li
            v-for="instrument in section.instruments"
            :key="instrument.id"
            class="flex items-center justify-between gap-3 py-2 ps-5 pe-3"
          >
            <span class="min-w-0 font-medium break-words text-highlighted">
              {{ instrument.name }}
            </span>
            <UButton
              icon="i-lucide-pencil"
              color="neutral"
              variant="ghost"
              :aria-label="`Modifier : ${instrument.name}`"
              :disabled="!canEdit"
              @click="dialog?.open(instrument)"
            />
          </li>
        </ListCard>
      </section>
    </div>

    <InstrumentDialog ref="instrumentDialog" />
  </div>
</template>
