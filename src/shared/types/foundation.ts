/** Mirrors Rust `FoundationStatus` (IPC diagnostic only). */
export interface FoundationStatus {
  workspace_root: string;
  database_path: string;
  applied_migrations: string[];
  schema_tables: string[];
}