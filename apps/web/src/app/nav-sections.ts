export interface NavSection {
  id: string;
  href: string;
  labelKey: string;
  /** Prefixos de caminho que mantêm o destino marcado (ex.: uma página de tópico marca Estudar). */
  prefixes: readonly string[];
}

export const NAV_SECTIONS: readonly NavSection[] = [
  { id: 'today', href: '/', labelKey: 'nav.today', prefixes: ['/'] },
  { id: 'study', href: '/study', labelKey: 'nav.study', prefixes: ['/study', '/topics'] },
  { id: 'review', href: '/review', labelKey: 'nav.review', prefixes: ['/review', '/mistake-log'] },
  { id: 'mock-exams', href: '/mock-exams', labelKey: 'nav.mockExams', prefixes: ['/mock-exams'] },
];

export function isCurrentSection(section: NavSection, pathname: string): boolean {
  if (section.id === 'today') return pathname === '/';
  return section.prefixes.some(
    (prefix) => pathname === prefix || pathname.startsWith(`${prefix}/`),
  );
}
