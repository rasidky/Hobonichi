<script setup lang="ts">
import { computed, onMounted, ref, watch } from "vue";
import { useRoute } from "vue-router";
import { Columns3, LayoutList, Plus, Search } from "@lucide/vue";
import { storeToRefs } from "pinia";
import { useTasksStore } from "@/features/tasks/stores/tasksStore";
import TasksViewNav from "@/features/tasks/components/TasksViewNav.vue";
import TaskListView from "@/features/tasks/components/TaskListView.vue";
import TaskKanbanView from "@/features/tasks/components/TaskKanbanView.vue";
import TaskDetailPanel from "@/features/tasks/components/TaskDetailPanel.vue";
import type { TaskStatus, TaskView } from "@/shared/types/tasks";
import HiButton from "@/shared/ui/HiButton.vue";
import HiInput from "@/shared/ui/HiInput.vue";
import HiLoadingOverlay from "@/shared/ui/HiLoadingOverlay.vue";
import { tasksApi } from "@/features/tasks/api/tasksApi";
import { useErrorStore } from "@/app/stores/error";

const route = useRoute();
const store = useTasksStore();
const errorStore = useErrorStore();
const {
  listLoading,
  detailLoading,
  tasks,
  detail,
  selectedId,
  projects,
  tags,
  view,
  projectId,
  query,
  sort,
  layout,
  viewTitle,
} = storeToRefs(store);

const quickTitle = ref("");
const readOnly = computed(() => view.value === "trash" || view.value === "archived");

function onNavigate(v: TaskView) {
  store.setView(v);
}

function selectProject(id: string) {
  store.setView("project", { projectId: id });
}

onMounted(() => {
  void store.init().then(() => {
    const project = route.query.project;
    const task = route.query.task;
    if (typeof project === "string") selectProject(project);
    if (typeof task === "string") void store.loadDetail(task);
  });
});

watch(query, () => {
  void store.loadTasks();
});

async function onQuickAdd(status?: TaskStatus) {
  const created = await store.quickCreate(quickTitle.value, status ?? "todo");
  if (created) quickTitle.value = "";
}

async function onKanbanQuick(status: TaskStatus, title: string) {
  await store.quickCreate(title, status);
}

async function onReorder(status: TaskStatus, orderedIds: string[]) {
  await store.reorderKanban(status, orderedIds);
}

async function onSubtaskAdd(title: string) {
  if (!detail.value || !title.trim()) return;
  try {
    await tasksApi.createSubtask(detail.value.task.id, title.trim());
    await store.loadDetail(detail.value.task.id);
    await store.loadTasks();
  } catch (err) {
    errorStore.report(err, "Subtask");
  }
}

async function onSubtaskToggle(id: string, done: boolean) {
  try {
    await tasksApi.updateSubtask({ id, status: done ? "done" : "todo" });
    if (detail.value) await store.loadDetail(detail.value.task.id);
    await store.loadTasks();
  } catch (err) {
    errorStore.report(err, "Subtask");
  }
}

async function onDuplicate() {
  if (!detail.value) return;
  try {
    const dup = await tasksApi.duplicateTask(detail.value.task.id);
    await store.refresh();
    await store.loadDetail(dup.task.id);
  } catch (err) {
    errorStore.report(err, "Duplicate");
  }
}

async function onArchive() {
  if (!detail.value) return;
  try {
    await tasksApi.archiveTask(detail.value.task.id);
    await store.refresh();
  } catch (err) {
    errorStore.report(err, "Archive");
  }
}

async function onTrash() {
  if (!detail.value) return;
  try {
    await tasksApi.trashTask(detail.value.task.id);
    await store.refresh();
  } catch (err) {
    errorStore.report(err, "Delete");
  }
}

function promptNewProject() {
  const n = window.prompt("Project name");
  if (n) void store.createProject(n);
}
</script>

<template>
  <div class="relative flex h-full min-h-0 bg-brand-paper dark:bg-zinc-950">
    <HiLoadingOverlay v-if="listLoading && !store.initialized" class="absolute inset-0 z-20" label="Loading tasks…" />

    <aside
      class="flex w-52 shrink-0 flex-col border-r border-zinc-200/80 bg-shell-sidebar dark:border-zinc-800 dark:bg-zinc-900/80"
    >
      <TasksViewNav :active="view" :project-id="projectId" @navigate="onNavigate" />
      <div class="border-t border-zinc-200/80 p-2 dark:border-zinc-800">
        <p class="px-2 pb-1 text-[10px] font-semibold uppercase tracking-wide text-zinc-500">Projects</p>
        <button
          v-for="p in projects"
          :key="p.id"
          type="button"
          class="flex w-full items-center gap-2 rounded-md px-2 py-1.5 text-left text-sm hover:bg-white/70 dark:hover:bg-zinc-800"
          :class="view === 'project' && projectId === p.id ? 'bg-white font-medium dark:bg-zinc-800' : ''"
          @click="selectProject(p.id)"
        >
          <span class="size-2 rounded-full" :style="{ backgroundColor: p.color }" />
          <span class="truncate">{{ p.name }}</span>
        </button>
        <HiButton
          variant="ghost"
          size="sm"
          class="mt-1 w-full justify-start"
          @click="promptNewProject"
        >
          <Plus class="size-4" /> New project
        </HiButton>
      </div>
    </aside>

    <section class="flex min-w-0 flex-1 flex-col border-r border-zinc-200/80 dark:border-zinc-800">
      <header class="flex flex-wrap items-center gap-2 border-b border-zinc-200/80 px-4 py-3 dark:border-zinc-800">
        <h2 class="text-sm font-semibold text-brand-forest dark:text-brand-matcha">{{ viewTitle }}</h2>
        <div class="ml-auto flex items-center gap-2">
          <div class="relative">
            <Search class="pointer-events-none absolute left-2 top-2 size-4 text-zinc-400" />
            <HiInput v-model="query" class="w-44 pl-8" placeholder="Search…" @change="store.loadTasks()" />
          </div>
          <select
            v-model="sort"
            class="rounded-md border border-zinc-200 bg-white px-2 py-1.5 text-xs dark:border-zinc-700 dark:bg-zinc-900"
            @change="store.loadTasks()"
          >
            <option value="manual">Manual</option>
            <option value="due">Due date</option>
            <option value="priority">Priority</option>
            <option value="updated">Updated</option>
            <option value="title">Title</option>
          </select>
          <div class="flex rounded-md border border-zinc-200 dark:border-zinc-700">
            <button
              type="button"
              class="p-2"
              :class="layout === 'list' ? 'bg-brand-matcha/50' : ''"
              title="List view"
              @click="layout = 'list'"
            >
              <LayoutList class="size-4" />
            </button>
            <button
              type="button"
              class="p-2"
              :class="layout === 'kanban' ? 'bg-brand-matcha/50' : ''"
              title="Kanban board"
              @click="layout = 'kanban'"
            >
              <Columns3 class="size-4" />
            </button>
          </div>
        </div>
      </header>

      <form class="flex gap-2 border-b border-zinc-200/80 px-4 py-2 dark:border-zinc-800" @submit.prevent="onQuickAdd()">
        <HiInput v-model="quickTitle" class="flex-1" placeholder="Quick add task (Ctrl+Shift+T)…" />
        <HiButton type="submit" size="sm">Add</HiButton>
      </form>

      <div class="min-h-0 flex-1 overflow-y-auto">
        <TaskKanbanView
          v-if="layout === 'kanban'"
          :tasks="tasks"
          :selected-id="selectedId"
          @select="store.loadDetail"
          @reorder="onReorder"
          @quick-add="onKanbanQuick"
        />
        <TaskListView v-else :tasks="tasks" :selected-id="selectedId" @select="store.loadDetail" />
      </div>
    </section>

    <aside class="flex w-[26rem] shrink-0 flex-col">
      <TaskDetailPanel
        :detail="detail"
        :loading="detailLoading"
        :projects="projects"
        :tags="tags"
        :read-only="readOnly"
        @save="store.saveDetail"
        @duplicate="onDuplicate"
        @archive="onArchive"
        @trash="onTrash"
        @update:tags="store.setTaskTags"
        @subtask:add="onSubtaskAdd"
        @subtask:toggle="onSubtaskToggle"
        @refresh="detail && store.loadDetail(detail.task.id)"
      />
    </aside>
  </div>
</template>