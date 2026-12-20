// A sefer's own page (A4–A5, I5).
//
// The catalogue already carries who wrote a sefer, which edition its words come
// from, where they were found and under what terms. This is the one surface a
// reader can open from the shelf or a pane's header to see all of it beside what
// the shelf knows — how many segments are in it, how much of a scan has been
// read, where it stands — and to keep their own note about it.
//
// Nothing here decides what the facts are. `girsa_app::book` builds them from
// the work record and the shelf, including the credits, so the panel, the print
// sheet and the export cannot disagree about where a text came from.

import { api, type BookView as Book, type CreditRow } from "./api.ts";
import { about, area, button, choice, field, shut } from "./controls.ts";
import { dock, undock, wideAs } from "./dock.ts";
import { Latest } from "./latest.ts";
import { sefer } from "./names.ts";
import { proofMarks, proofSaid } from "./proof.ts";
import { say } from "./say.ts";
import { clearTrouble, sayTrouble } from "./trouble.ts";

/** What a credit line is called, in the window's language. */
export function creditLabel(of: string): string {
  if (of === "source") return say("bookCreditSource");
  if (of === "edition") return say("bookCreditEdition");
  if (of === "provenance") return say("bookCreditProvenance");
  if (of === "license") return say("bookCreditLicense");
  return say("bookCreditOther");
}

/** The value of a credit line. A source is a key in the corpus, so it is said
 * in the window's language too; an edition and a licence are already words. */
export function creditValue(credit: CreditRow): string {
  if (credit.of === "source") {
    if (credit.value === "sefaria") return say("fromSefaria");
    if (credit.value === "otzaria") return say("fromOtzaria");
    if (credit.value === "mine") return say("fromMine");
  }
  return credit.value;
}

function section(className: string, title?: string): HTMLElement {
  const out = document.createElement("section");
  out.className = className;
  if (title) {
    const heading = document.createElement("h3");
    heading.className = "book-section-title";
    heading.textContent = title;
    out.append(heading);
  }
  return out;
}

function row(label: string, value: string | null | undefined): HTMLElement | null {
  if (value === null || value === undefined || value === "") return null;
  const out = document.createElement("div");
  out.className = "book-field";
  const name = document.createElement("span");
  name.className = "book-field-name";
  name.textContent = label;
  const said = document.createElement("span");
  said.className = "book-field-value";
  said.textContent = value;
  out.append(name, said);
  return out;
}

function rows(target: HTMLElement, facts: Array<HTMLElement | null>): void {
  for (const fact of facts) if (fact) target.append(fact);
}

export class BookView {
  readonly element: HTMLElement;
  private readonly body: HTMLElement;
  private readonly note: HTMLElement;
  private readonly draws = new Latest();
  private slug: string | null = null;
  private saving = false;
  private changedBook: () => void = () => {};

  get isOpen(): boolean {
    return this.element.classList.contains("is-open");
  }

  constructor() {
    this.element = document.createElement("section");
    this.element.className = "book";
    this.element.setAttribute("aria-label", say("bookTitle"));

    const head = document.createElement("header");
    head.className = "book-head";
    const title = document.createElement("span");
    title.className = "book-title";
    title.textContent = say("bookTitle");
    this.note = document.createElement("span");
    this.note.className = "book-note";
    head.append(title, this.note, shut(() => this.close()));

    this.body = document.createElement("div");
    this.body.className = "book-body";
    this.element.append(head, about(say("bookAbout")), this.body);
  }

  /** Told when the per-sefer font changed, so the open pane can use it. */
  onChanged(fn: () => void): void {
    this.changedBook = fn;
  }

  async toggle(slug: string): Promise<void> {
    if (this.isOpen && this.slug === slug) {
      this.close();
      return;
    }
    await this.show(slug);
  }

  async show(slug: string): Promise<void> {
    this.slug = slug;
    this.element.classList.add("is-open");
    dock("book", wideAs("--book-wide"));
    this.note.textContent = say("bookLoading");
    clearTrouble(this.note);
    this.body.replaceChildren();
    await this.draws.attempt(
      () => api.bookDetails(slug),
      (book) => {
        this.draw(book);
        this.note.textContent = "";
      },
      (e) => sayTrouble(this.note, e, "book"),
    );
  }

  close(): void {
    this.element.classList.remove("is-open");
    undock("book");
    this.draws.take();
    this.slug = null;
    this.body.replaceChildren();
  }

  private draw(book: Book): void {
    const body = document.createElement("div");
    body.className = "book-content";

    const name = document.createElement("h2");
    name.className = "book-name";
    name.textContent = sefer(book.work);
    body.append(name);

    const identity = section("book-section", say("bookIdentity"));
    rows(identity, [
      row(say("bookAuthor"), book.work.author),
      row(say("bookEra"), book.work.era),
      row(say("bookDate"), book.comp_date),
      row(say("bookCategories"), book.work.categories.join(" · ")),
      row(say("bookKind"), book.work.scan ? say("bookScan") : say("bookText")),
      row(say("bookEdition"), book.edition),
      row(say("bookProvenance"), book.provenance),
      row(say("bookLicense"), book.license),
      row(say("bookSections"), book.sections.join(" · ")),
      row(say("bookShelf"), book.shelves.join(" · ")),
      row(say("bookFile"), book.path),
    ]);
    if (identity.querySelector(".book-field")) {
      const readOnly = document.createElement("p");
      readOnly.className = "book-readonly";
      readOnly.textContent = say("bookReadOnly");
      identity.append(readOnly);
      body.append(identity);
    }

    const counts = section("book-section", say("bookCounts"));
    rows(counts, [
      row(say("bookSegments"), String(book.segments)),
      row(say("bookPages"), book.work.scan || book.pages > 0 ? String(book.pages) : null),
      row(say("bookFixes"), String(book.fixes)),
      row(say("bookMarks"), String(book.marks)),
    ]);
    body.append(counts);

    const proof = section("book-section", say("bookProof"));
    if (book.work.scan) {
      const reading = book.reading;
      rows(proof, [
        row(
          say("bookPagesRead"),
          reading ? `${reading.read} / ${reading.pages}` : `0 / ${book.pages}`,
        ),
        row(say("bookPaged"), book.paged ? say("bookPagedYes") : say("bookPagedNo")),
        row(say("bookScanOf"), book.scan_of),
        row(say("bookReadBy"), reading?.by.join(" · ")),
        row(say("bookEngine"), reading?.engine ?? say("bookNoEngine")),
        row(say("bookStranded"), reading ? String(reading.stranded) : null),
      ]);
      const rate = document.createElement("p");
      rate.className = "book-readonly";
      rate.textContent = say("bookProofRate");
      proof.append(rate);
    } else {
      const none = document.createElement("p");
      none.className = "book-not-scan";
      none.textContent = say("bookNotScan");
      proof.append(none);
    }
    body.append(proof);

    const credits = section("book-section", say("bookCredits"));
    const generated = document.createElement("p");
    generated.className = "book-credits-about";
    generated.textContent = say("bookCreditsAbout");
    credits.append(generated);
    for (const credit of book.credits) {
      const line = row(creditLabel(credit.of), creditValue(credit));
      if (line) credits.append(line);
    }
    body.append(credits);

    const face = section("book-section", say("bookFont"));
    const names = choice(say("bookFontLabel"), "book-font");
    const fallback = document.createElement("option");
    fallback.value = "";
    fallback.textContent = say("bookFontDefault");
    names.append(fallback);
    for (const family of (book.fonts ?? []).filter((one) => one)) {
      const option = document.createElement("option");
      option.value = family;
      option.textContent = family;
      names.append(option);
    }
    names.value = book.font ?? "";
    names.addEventListener("change", () => void this.saveFont(book.work.slug, names.value));
    face.append(names);
    body.append(face);

    // K2: per-sefer paper and width, falling back to the window's own look.
    const look = section("book-section", say("bookLook"));
    const paper = choice(say("bookLookPaper"), "book-paper");
    const defaultPaper = document.createElement("option");
    defaultPaper.value = "";
    defaultPaper.textContent = say("bookLookDefault");
    paper.append(defaultPaper);
    for (const [value, label] of [
      ["light", say("paperLight")],
      ["sepia", say("paperSepia")],
      ["night", say("paperNight")],
    ] as const) {
      const option = document.createElement("option");
      option.value = value;
      option.textContent = label;
      paper.append(option);
    }
    paper.value = book.look?.paper ?? "";
    paper.addEventListener("change", () =>
      void this.saveLook(book.work.slug, paper.value || null, book.look?.column_ch ?? null),
    );
    const width = field(say("bookLookWidth"), {
      className: "book-width",
      inputMode: "numeric",
      placeholder: say("bookLookDefault"),
      value: book.look?.column_ch ? String(book.look.column_ch) : "",
    });
    width.addEventListener("change", () => {
      const typed = width.value.trim();
      const widthCh = typed === "" ? null : Number.parseInt(typed, 10);
      if (widthCh !== null && (!Number.isInteger(widthCh) || widthCh < 0 || widthCh > 200)) {
        this.note.textContent = say("bookLookWidthBad");
        return;
      }
      void this.saveLook(book.work.slug, paper.value || null, widthCh === 0 ? null : widthCh);
    });
    look.append(paper, width);
    body.append(look);

    if (book.work.scan && book.proof) {
      const proof = section("book-section book-proof", say("proofBook"));
      const line = document.createElement("p");
      line.className = "book-proof-line";
      const badge = document.createElement("span");
      badge.className = "book-proof-badge";
      badge.textContent = proofMarks(book.proof).mark;
      badge.title = proofMarks(book.proof).title;
      const said = document.createElement("span");
      said.className = "book-proof-said";
      said.textContent = proofSaid(book.proof);
      line.append(badge, said);
      proof.append(line);
      body.append(proof);
    }

    const own = section("book-own", say("bookReaderNote"));
    const input = area(say("bookNote"), {
      className: "book-note-input",
      dir: "auto",
      placeholder: say("bookNoteHint"),
      value: book.note,
    });
    const save = button(say("bookNoteSave"), say("bookNoteSave"), () =>
      this.saveNote(input, book.work.slug),
    );
    own.append(input, save);
    body.append(own);

    this.body.replaceChildren(body);
  }

  private async saveFont(slug: string, font: string): Promise<void> {
    if (this.saving) return;
    this.saving = true;
    this.note.textContent = say("bookSaving");
    clearTrouble(this.note);
    try {
      const saved = await api.setBookFont(slug, font || null);
      if (this.slug !== slug) return;
      this.draw(saved);
      this.note.textContent = say("bookFontSaved");
      this.changedBook();
    } catch (e) {
      sayTrouble(this.note, e, "book");
    } finally {
      this.saving = false;
    }
  }

  private async saveLook(slug: string, paper: string | null, columnCh: number | null): Promise<void> {
    if (this.saving) return;
    this.saving = true;
    this.note.textContent = say("bookSaving");
    clearTrouble(this.note);
    try {
      const saved = await api.setBookLook(slug, paper, columnCh);
      if (this.slug !== slug) return;
      this.draw(saved);
      this.note.textContent = say("bookLookSaved");
      this.changedBook();
    } catch (e) {
      sayTrouble(this.note, e, "book");
    } finally {
      this.saving = false;
    }
  }

  private async saveNote(input: HTMLTextAreaElement, slug: string): Promise<void> {
    if (this.saving) return;
    this.saving = true;
    this.note.textContent = say("bookSaving");
    clearTrouble(this.note);
    try {
      const saved = await api.bookNote(slug, input.value);
      if (this.slug !== slug) return;
      this.draw(saved);
      this.note.textContent = say("bookNoteSaved");
    } catch (e) {
      sayTrouble(this.note, e, "book");
    } finally {
      this.saving = false;
    }
  }
}
