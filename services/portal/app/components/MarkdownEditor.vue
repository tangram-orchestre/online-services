<script setup lang="ts">
import type {
  EditorProps,
  EditorToolbarItem,
  EditorToolbarProps,
} from "@nuxt/ui";

/** Edits a Markdown text, or only shows it when `readOnly`. */
const { readOnly } = defineProps<{ readOnly?: boolean }>();

const model = defineModel<string>({ required: true });

// Only what Markdown can express: it has no underline.
const starterKit: EditorProps["starterKit"] = {
  underline: false,
  codeBlock: false,
  // The first level is the title of the page.
  heading: { levels: [2, 3] },
};

type Editor = EditorToolbarProps["editor"];

/** Nuxt UI's own link button asks for the address in English. */
const toggleLink = (editor: Editor) => {
  if (editor.isActive("link")) {
    editor.chain().focus().extendMarkRange("link").unsetLink().run();
    return;
  }
  const href = prompt("Adresse du lien :", "https://")?.trim();
  if (href) editor.chain().focus().setLink({ href }).run();
};

const toolbar = (editor: Editor): EditorToolbarItem[][] => [
  [
    {
      kind: "heading",
      level: 2,
      icon: "i-lucide-heading-2",
      tooltip: { text: "Titre" },
    },
    {
      kind: "heading",
      level: 3,
      icon: "i-lucide-heading-3",
      tooltip: { text: "Sous-titre" },
    },
  ],
  [
    {
      kind: "mark",
      mark: "bold",
      icon: "i-lucide-bold",
      tooltip: { text: "Gras" },
    },
    {
      kind: "mark",
      mark: "italic",
      icon: "i-lucide-italic",
      tooltip: { text: "Italique" },
    },
    {
      icon: "i-lucide-link",
      tooltip: { text: "Lien (sur le texte sélectionné)" },
      active: editor.isActive("link"),
      disabled: editor.state.selection.empty && !editor.isActive("link"),
      onClick: () => toggleLink(editor),
    },
  ],
  [
    {
      kind: "bulletList",
      icon: "i-lucide-list",
      tooltip: { text: "Liste à puces" },
    },
    {
      kind: "orderedList",
      icon: "i-lucide-list-ordered",
      tooltip: { text: "Liste numérotée" },
    },
    {
      kind: "blockquote",
      icon: "i-lucide-quote",
      tooltip: { text: "Citation" },
    },
  ],
  [
    { kind: "undo", icon: "i-lucide-undo", tooltip: { text: "Annuler" } },
    { kind: "redo", icon: "i-lucide-redo", tooltip: { text: "Rétablir" } },
  ],
];
</script>

<template>
  <UEditor
    v-if="readOnly"
    :model-value="model"
    content-type="markdown"
    :starter-kit="starterKit"
    :image="false"
    :mention="false"
    :editable="false"
    :ui="{ base: 'sm:px-0' }"
  />
  <UEditor
    v-else
    v-slot="{ editor }"
    v-model="model"
    content-type="markdown"
    :starter-kit="starterKit"
    :image="false"
    :mention="false"
    class="rounded-md border border-accented focus-within:border-primary"
    :ui="{ base: 'min-h-72 px-4 py-4 sm:px-4' }"
  >
    <UEditorToolbar
      :editor="editor"
      :items="toolbar(editor)"
      class="sticky -top-4 z-10 flex-wrap rounded-t-md border-b border-default bg-default p-1.5 sm:-top-6"
    />
  </UEditor>
</template>
