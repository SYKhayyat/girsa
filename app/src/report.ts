// A reader's report about a page (G11, I4).
//
// The bundle is composed in the reader's language and written by the shell
// under their personal folder: no account, no network, no telemetry. Only the
// facts named here go in; an absent fact is omitted rather than filled with a
// guess.

import { say } from "./say.ts";

/** The most passage text a report carries. */
export const REPORT_PASSAGE = 1200;

export interface ReportFacts {
  sefer: string;
  slug: string;
  place: string;
  selected?: string;
  passage?: string;
  trouble?: string;
  window?: string;
  when?: string;
}

/** Trim and cap a passage so a report of one line never becomes a whole sefer. */
export function reportPassage(text: string, max = REPORT_PASSAGE): string {
  const clean = text.trim();
  if (clean.length <= max) return clean;
  return `${clean.slice(0, max)}…`;
}

/** The body of the report file (the version header is added by the shell). */
export function reportText(facts: ReportFacts): string {
  const lines: string[] = [];
  const add = (label: string, value: string | undefined): void => {
    const clean = value?.trim();
    if (clean) lines.push(`${label}: ${clean}`);
  };
  add(say("reportSefer"), facts.sefer);
  add(say("reportSlug"), facts.slug);
  add(say("reportPlace"), facts.place);
  add(say("reportSelected"), facts.selected);
  add(say("reportTrouble"), facts.trouble);
  add(say("reportWindow"), facts.window);
  add(say("reportWhen"), facts.when);
  const passage = reportPassage(facts.passage ?? "");
  if (passage) lines.push(`${say("reportPassage")}:\n${passage}`);
  return lines.join("\n");
}
