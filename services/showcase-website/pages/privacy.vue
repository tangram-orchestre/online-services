<script setup lang="ts">
import { marked } from "marked";
import { getPublicPrivacyNotices } from "~/client";

const route = useRoute();

/** Every version, the one in force first. */
const { data: notices } = await getPublicPrivacyNotices({
  composable: "useAsyncData",
  key: "getPublicPrivacyNotices",
});

const current = computed(() => notices.value?.[0]);

/** The version asked for with `?version=`, by default the one in force. */
const notice = computed(
  () =>
    notices.value?.find((n) => String(n.version) === route.query.version) ??
    current.value,
);

// Committed with the backend's code, so its HTML can be trusted.
const html = computed(() =>
  notice.value ? marked.parse(notice.value.body, { async: false }) : "",
);

const formatDate = (date: string) =>
  new Date(date).toLocaleDateString("fr-FR", {
    dateStyle: "long",
    timeZone: "Europe/Paris",
  });
</script>

<template>
  <Head>
    <Title>Confidentialité - Tangram Orchestre</Title>
  </Head>

  <div class="flex min-h-screen flex-col">
    <header class="bg-white p-4 text-center text-gray-800 shadow-xl">
      <!-- Not a NuxtLink: the home page's navigation bar only works on a full
      page load. -->
      <a href="/" class="roboto-light text-4xl">TANGRAM</a>
    </header>

    <main class="mx-auto w-full max-w-screen-md grow px-6 py-12">
      <h1 class="oswald text-center text-4xl tracking-wider sm:text-6xl">
        CONFIDENTIALITÉ
      </h1>
      <template v-if="notice">
        <p v-if="notice === current" class="mt-4 text-center text-slate-600">
          En vigueur depuis le {{ formatDate(notice.published_at) }}
        </p>
        <p v-else class="mt-4 text-center text-slate-600">
          Ancienne version, publiée le {{ formatDate(notice.published_at) }}.
          <a href="/privacy" class="underline underline-offset-2"
            >Lire la version en vigueur</a
          >
        </p>
        <div class="notice raleway mt-8 sm:text-lg" v-html="html" />
        <!-- Not NuxtLinks: they would not scroll back to the top when only the
        version changes. -->
        <section
          v-if="notices && notices.length > 1"
          class="raleway mt-12 border-t border-slate-300 pt-6"
        >
          <h2 class="text-xl font-bold">Historique des versions</h2>
          <ul class="mt-3 space-y-2">
            <li v-for="n in notices" :key="n.version">
              <a
                :href="
                  n === current ? '/privacy' : `/privacy?version=${n.version}`
                "
                :aria-current="n === notice ? 'page' : undefined"
                class="underline underline-offset-2 hover:text-slate-600 aria-[current]:font-bold aria-[current]:no-underline"
                >Version {{ n.version }}, publiée le
                {{ formatDate(n.published_at) }}</a
              >
              <template v-if="n === current"> (en vigueur)</template>
            </li>
          </ul>
        </section>
      </template>
      <p v-else class="raleway mt-8 text-center">
        Ce texte est momentanément indisponible. Vous pouvez nous écrire à
        <a href="mailto:contact@tangram-orchestre.fr" class="underline"
          >contact@tangram-orchestre.fr</a
        >.
      </p>
    </main>

    <TheFooter />
  </div>
</template>

<style scoped>
.notice :deep(h2) {
  @apply mb-3 mt-10 text-3xl;
  font-family: "Lilita One", sans-serif;
}

.notice :deep(h3) {
  @apply mb-2 mt-6 text-xl font-bold;
}

.notice :deep(p) {
  @apply my-3;
}

.notice :deep(ul) {
  @apply my-3 list-disc space-y-2 pl-6;
}

.notice :deep(a) {
  @apply underline underline-offset-2 hover:text-slate-600;
}
</style>
