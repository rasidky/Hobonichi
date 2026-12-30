import type { Tag } from "@/shared/types/notes";

export interface JournalEntrySummary {
  id: string;
  entryDate: string;
  title: string;
  excerpt: string;
  isFavorite: boolean;
  updatedAt: string;
}

export interface JournalLink {
  entityType: string;
  entityId: string;
}

export interface JournalEntryDetail {
  entry: JournalEntrySummary;
  body: string;
  contentHash: string;
  tags: Tag[];
  links: JournalLink[];
}

export interface JournalTemplate {
  id: string;
  name: string;
  description: string;
  bodyTemplate: string;
  isSystem: boolean;
  isDefaultDaily: boolean;
  sortOrder: number;
}

export interface JournalSearchHit {
  entryId: string;
  entryDate: string;
  title: string;
  snippet: string;
}