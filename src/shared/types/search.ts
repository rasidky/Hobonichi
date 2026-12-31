export interface GlobalSearchHit {
  entityType: string;
  entityId: string;
  title: string;
  snippet: string;
  context: string;
  updatedAt: string;
  score: number;
  isFavorite: boolean;
  isArchived: boolean;
}

export interface GlobalSearchResult {
  hits: GlobalSearchHit[];
  query: string;
  totalEstimate: number;
}

export interface GlobalSearchInput {
  query: string;
  entityTypes?: string[];
  projectId?: string;
  tagId?: string;
  includeTrash?: boolean;
  includeArchived?: boolean;
  limit?: number;
  offset?: number;
}

export interface SearchIndexStatus {
  schemaVersion: number;
  lastRebuildAt?: string | null;
  tasksIndexed: number;
  eventsIndexed: number;
  projectsIndexed: number;
}

export interface SavedSearch {
  id: string;
  name: string;
  query: string;
  sortOrder: number;
  createdAt: string;
  updatedAt: string;
}

export interface CreateSavedSearchInput {
  name: string;
  query: string;
  sortOrder?: number;
}

export interface UpdateSavedSearchInput {
  id: string;
  name?: string;
  query?: string;
  sortOrder?: number;
}

export interface SearchBenchmarkResult {
  iterations: number;
  totalMs: number;
  perQueryMs: SearchBenchmarkSample[];
}

export interface SearchBenchmarkSample {
  query: string;
  durationMs: number;
  hitCount: number;
}

export const SEARCH_ENTITY_LABELS: Record<string, string> = {
  note: "Notes",
  task: "Tasks",
  sql: "SQL",
  file: "Files",
  journal: "Journal",
  event: "Events",
  project: "Projects",
};

export const SEARCH_SYNTAX_HINT =
  "type:note tag:work after:2026-01-01 ext:pdf is:favorite dialect:postgres";