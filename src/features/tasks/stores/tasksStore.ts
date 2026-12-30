import { computed, reactive, ref } from "vue";
import { defineStore } from "pinia";
import { useErrorStore } from "@/app/stores/error";
import { tasksApi, localDateIso } from "@/features/tasks/api/tasksApi";
import type {
  ListTasksInput,
  ProjectSummary,
  TaskDetail,
  TaskSort,
  TaskSummary,
  TaskView,
} from "@/shared/types/tasks";
import type { Tag } from "@/shared/types/notes";

export type TasksLayoutMode = "list" | "kanban";

export const useTasksStore = defineStore("tasks", () => {
  const errorStore = useErrorStore();

  const initialized = ref(false);
  const listLoading = ref(false);
  const detailLoading = ref(false);

  const projects = ref<ProjectSummary[]>([]);
  const tags = ref<Tag[]>([]);
  const tasks = ref<TaskSummary[]>([]);
  const detail = ref<TaskDetail | null>(null);
  const selectedId = ref<string | null>(null);

  const view = ref<TaskView>("inbox");
  const projectId = ref<string | null>(null);
  const query = ref("");
  const sort = ref<TaskSort>("manual");
  const layout = ref<TasksLayoutMode>("list");
  const kanbanProjectFilter = ref<string | null>(null);

  const filter = reactive({
    tagId: null as string | null,
    status: null as string | null,
  });

  const viewTitle = computed(() => {
    if (view.value === "project" && projectId.value) {
      const p = projects.value.find((x) => x.id === projectId.value);
      return p?.name ?? "Project";
    }
    const labels: Record<TaskView, string> = {
      inbox: "Inbox",
      today: "Today",
      upcoming: "Upcoming",
      overdue: "Overdue",
      all: "All Tasks",
      completed: "Completed",
      archived: "Archived",
      trash: "Trash",
      project: "Project",
    };
    return labels[view.value];
  });

  function listInput(): ListTasksInput {
    const input: ListTasksInput = {
      view: view.value,
      projectId: view.value === "project" ? projectId.value : null,
      tagId: filter.tagId,
      query: query.value.trim() || null,
      sort: sort.value,
      status: filter.status as ListTasksInput["status"],
    };
    if (view.value === "today" || view.value === "upcoming" || view.value === "overdue") {
      input.clientLocalDate = localDateIso();
    }
    return input;
  }

  async function loadProjects() {
    try {
      projects.value = await tasksApi.listProjects(false);
    } catch (err) {
      errorStore.report(err, "Loading projects");
    }
  }

  async function loadTags() {
    try {
      tags.value = await tasksApi.listTags();
    } catch (err) {
      errorStore.report(err, "Loading tags");
    }
  }

  async function loadTasks() {
    listLoading.value = true;
    try {
      tasks.value = await tasksApi.listTasks(listInput());
      if (selectedId.value && !tasks.value.some((t) => t.id === selectedId.value)) {
        if (view.value !== "trash") selectedId.value = tasks.value[0]?.id ?? null;
      }
      if (!selectedId.value && tasks.value.length > 0) {
        selectedId.value = tasks.value[0].id;
      }
      if (selectedId.value) await loadDetail(selectedId.value, { silent: true });
      else detail.value = null;
    } catch (err) {
      errorStore.report(err, "Loading tasks");
    } finally {
      listLoading.value = false;
    }
  }

  async function loadDetail(id: string, opts?: { silent?: boolean }) {
    if (!opts?.silent) detailLoading.value = true;
    try {
      detail.value = await tasksApi.getTask(id);
      selectedId.value = id;
    } catch (err) {
      errorStore.report(err, "Loading task");
    } finally {
      detailLoading.value = false;
    }
  }

  async function init() {
    if (initialized.value) return;
    await Promise.all([loadProjects(), loadTags()]);
    await loadTasks();
    initialized.value = true;
  }

  async function refresh() {
    await Promise.all([loadProjects(), loadTags(), loadTasks()]);
  }

  function setView(next: TaskView, opts?: { projectId?: string | null }) {
    view.value = next;
    if (opts && "projectId" in opts) projectId.value = opts.projectId ?? null;
    if (next === "project" && !projectId.value && projects.value[0]) {
      projectId.value = projects.value[0].id;
    }
    void loadTasks();
  }

  async function quickCreate(title: string, status = "todo") {
    const trimmed = title.trim();
    if (!trimmed) return null;
    try {
      const project =
        view.value === "project"
          ? projectId.value
          : kanbanProjectFilter.value ?? (view.value === "inbox" ? null : projectId.value);
      const created = await tasksApi.createTask({
        title: trimmed,
        status,
        projectId: project,
      });
      await refresh();
      await loadDetail(created.task.id);
      return created;
    } catch (err) {
      errorStore.report(err, "Creating task");
      return null;
    }
  }

  async function saveDetail(payload: {
    title: string;
    description: string;
    status: string;
    priority: number;
    projectId: string | null;
    startAt: string | null;
    dueAt: string | null;
    recurrenceRule: string | null;
    reminderMinutes: number | null;
  }) {
    if (!detail.value) return;
    try {
      detail.value = await tasksApi.updateTask({
        id: detail.value.task.id,
        ...payload,
      });
      await loadTasks();
    } catch (err) {
      errorStore.report(err, "Saving task");
    }
  }

  async function reorderKanban(status: string, orderedIds: string[]) {
    try {
      await tasksApi.reorderTasks(status, orderedIds);
      await loadTasks();
    } catch (err) {
      errorStore.report(err, "Reordering tasks");
    }
  }

  async function moveTaskToStatus(taskId: string, status: string, columnIds: string[]) {
    const without = columnIds.filter((id) => id !== taskId);
    const ordered = [taskId, ...without];
    await reorderKanban(status, ordered);
  }

  async function setTaskTags(tagIds: string[]) {
    if (!detail.value) return;
    try {
      detail.value = await tasksApi.setTaskTags(detail.value.task.id, tagIds);
      await loadTasks();
    } catch (err) {
      errorStore.report(err, "Updating tags");
    }
  }

  async function createProject(name: string) {
    try {
      const p = await tasksApi.createProject({ name });
      await loadProjects();
      setView("project", { projectId: p.id });
      return p;
    } catch (err) {
      errorStore.report(err, "Creating project");
      return null;
    }
  }

  async function deleteProject(id: string, moveTasksToInbox: boolean) {
    try {
      await tasksApi.deleteProject(id, moveTasksToInbox);
      if (projectId.value === id) setView("inbox", { projectId: null });
      await refresh();
    } catch (err) {
      errorStore.report(err, "Deleting project");
    }
  }

  return {
    initialized,
    listLoading,
    detailLoading,
    projects,
    tags,
    tasks,
    detail,
    selectedId,
    view,
    projectId,
    query,
    sort,
    layout,
    kanbanProjectFilter,
    filter,
    viewTitle,
    init,
    refresh,
    loadTasks,
    loadDetail,
    loadProjects,
    setView,
    quickCreate,
    saveDetail,
    reorderKanban,
    moveTaskToStatus,
    setTaskTags,
    createProject,
    deleteProject,
    listInput,
  };
});