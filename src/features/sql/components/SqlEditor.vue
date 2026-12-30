<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from "vue";
import { EditorState, Compartment } from "@codemirror/state";
import {
  EditorView,
  keymap,
  lineNumbers,
  highlightActiveLine,
  highlightActiveLineGutter,
  drawSelection,
  dropCursor,
  rectangularSelection,
} from "@codemirror/view";
import { defaultKeymap, history, historyKeymap, indentWithTab } from "@codemirror/commands";
import {
  bracketMatching,
  defaultHighlightStyle,
  foldGutter,
  foldKeymap,
  HighlightStyle,
  indentOnInput,
  syntaxHighlighting,
} from "@codemirror/language";
import { sql, MySQL, PostgreSQL, SQLite, MSSQL, StandardSQL } from "@codemirror/lang-sql";
import { tags as t } from "@lezer/highlight";
import { useThemeStore } from "@/app/stores/theme";
import type { SqlDialect } from "@/shared/types/sql";

const props = defineProps<{
  modelValue: string;
  dialect?: SqlDialect | string;
  readOnly?: boolean;
  ariaLabel?: string;
}>();

const emit = defineEmits<{
  "update:modelValue": [value: string];
  save: [];
}>();

const theme = useThemeStore();
const host = ref<HTMLDivElement | null>(null);
let view: EditorView | null = null;
const languageCompartment = new Compartment();
const themeCompartment = new Compartment();
const readOnlyCompartment = new Compartment();

function dialectExtension(dialect: string) {
  switch (dialect) {
    case "mysql":
      return sql({ dialect: MySQL });
    case "postgres":
      return sql({ dialect: PostgreSQL });
    case "sqlite":
      return sql({ dialect: SQLite });
    case "mssql":
      return sql({ dialect: MSSQL });
    case "oracle":
    case "generic":
    default:
      return sql({ dialect: StandardSQL });
  }
}

const languageExtensions = computed(() => dialectExtension(props.dialect ?? "generic"));

function buildHighlightStyle() {
  return HighlightStyle.define([
    { tag: t.keyword, class: "cm-h-keyword" },
    { tag: [t.string, t.special(t.string)], class: "cm-h-string" },
    { tag: [t.number, t.bool, t.null], class: "cm-h-number" },
    { tag: [t.comment, t.lineComment, t.blockComment], class: "cm-h-comment" },
    { tag: [t.operator, t.operatorKeyword, t.punctuation], class: "cm-h-operator" },
    { tag: [t.typeName, t.className], class: "cm-h-type" },
    { tag: [t.function(t.variableName)], class: "cm-h-function" },
    { tag: [t.propertyName], class: "cm-h-property" },
  ]);
}

function baseTheme(dark: boolean) {
  return EditorView.theme(
    {
      "&": {
        height: "100%",
        fontSize: "0.875rem",
        fontFamily: "ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace",
        backgroundColor: "transparent",
        color: dark ? "#e4e4e7" : "#18181b",
      },
      ".cm-scroller": { fontFamily: "inherit" },
      ".cm-gutters": {
        backgroundColor: dark ? "rgba(24,24,27,0.5)" : "rgba(250,250,250,0.8)",
        borderRight: dark ? "1px solid #3f3f46" : "1px solid #e4e4e7",
      },
      ".cm-activeLineGutter": {
        backgroundColor: dark ? "rgba(63,63,70,0.45)" : "rgba(228,228,231,0.65)",
      },
      ".cm-activeLine": {
        backgroundColor: dark ? "rgba(63,63,70,0.25)" : "rgba(244,244,245,0.9)",
      },
    },
    { dark },
  );
}

function readOnlyExtension(readOnly: boolean) {
  return [EditorState.readOnly.of(readOnly), EditorView.editable.of(!readOnly)];
}

function buildState(doc: string) {
  return EditorState.create({
    doc,
    extensions: [
      lineNumbers(),
      highlightActiveLineGutter(),
      highlightActiveLine(),
      history(),
      drawSelection(),
      dropCursor(),
      rectangularSelection(),
      indentOnInput(),
      bracketMatching(),
      foldGutter(),
      syntaxHighlighting(buildHighlightStyle()),
      syntaxHighlighting(defaultHighlightStyle, { fallback: true }),
      EditorView.lineWrapping,
      languageCompartment.of(languageExtensions.value),
      themeCompartment.of(baseTheme(theme.isDark)),
      readOnlyCompartment.of(readOnlyExtension(props.readOnly ?? false)),
      EditorView.contentAttributes.of({
        "aria-label": props.ariaLabel ?? "SQL editor",
        spellcheck: "false",
      }),
      EditorView.updateListener.of((update) => {
        if (update.docChanged) {
          emit("update:modelValue", update.state.doc.toString());
        }
      }),
      keymap.of([
        {
          key: "Mod-s",
          preventDefault: true,
          run: () => {
            emit("save");
            return true;
          },
        },
        ...historyKeymap,
        ...foldKeymap,
        ...defaultKeymap,
        indentWithTab,
      ]),
    ],
  });
}

onMounted(() => {
  if (!host.value) return;
  view = new EditorView({
    state: buildState(props.modelValue),
    parent: host.value,
  });
});

onBeforeUnmount(() => {
  view?.destroy();
  view = null;
});

watch(
  () => props.modelValue,
  (value) => {
    if (!view) return;
    const current = view.state.doc.toString();
    if (current === value) return;
    view.dispatch({
      changes: { from: 0, to: current.length, insert: value },
    });
  },
);

watch(
  () => props.dialect,
  () => {
    view?.dispatch({
      effects: languageCompartment.reconfigure(languageExtensions.value),
    });
  },
);

watch(
  () => theme.isDark,
  (dark) => {
    view?.dispatch({
      effects: themeCompartment.reconfigure(baseTheme(dark)),
    });
  },
);

watch(
  () => props.readOnly,
  (readOnly) => {
    view?.dispatch({
      effects: readOnlyCompartment.reconfigure(readOnlyExtension(readOnly ?? false)),
    });
  },
);
</script>

<template>
  <div ref="host" class="h-full min-h-0 overflow-hidden" />
</template>