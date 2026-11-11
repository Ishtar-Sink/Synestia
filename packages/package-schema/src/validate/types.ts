export interface PackageIssue {
  path: string;
  reason: string;
}

export interface PackageCounts {
  themes: number;
  topics: number;
  lessons: number;
  questions: number;
  cards: number;
  essays: number;
  mockExams: number;
}

export interface ValidationResult {
  ok: boolean;
  issues: PackageIssue[];
  counts: PackageCounts;
}
