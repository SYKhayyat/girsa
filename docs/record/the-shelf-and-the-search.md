# The shelf, and searching it

*← [Building it, and checking it](building-and-checking.md) · [The record](../the-record.md) · [The Ksav loop](the-ksav-loop.md) →*

---

**Tier 0 through Tier 8 are done — the corpus is on the shelf, the graph is on
top of it, there is a window, all five ways of searching it, the Ksav loop in
both directions, corrections as an overlay that never touches the text, a link
graph you can argue with, and scans that are citable and readable. Tier 9 is
nearly done: what you write is a sefer on your own shelf joined to the sugya by
the same kind of edge as Rashi; the transmission chain runs forward from a
Gemara to how it became halacha and back from a ruling to where it came from,
along the axis of *when the seforim were written* rather than which way the
corpus happened to store an edge; the whole library answers a program over MCP
with the same refusals it gives a person; and the semantic lane is in, off until
you turn it on, over a model you side-load and a corpus you choose. **The spec is
built.** All four verify commands green in all three repositories.

The work orders behind that, and what each one is asserted on, are in
[`BUILDER.md`](../../BUILDER.md) under *What holds, per work order* — twenty rows of
`W`-numbers, which are a builder's index and were living in a reader's document.
Everything in this file below here is the reasoning, and it does not need them.

The segments file is the load-bearing part and it is worth one line: each record
**carries its own id**, so the file can be sorted, reordered, appended to or
diffed and every anchor still names the same words. A file whose ids were its
line numbers would have quietly reintroduced the defect the whole project exists
to leave.

Where a link did **not** land, in full — because a rate without its remainder is
not a measurement:

| | rows | |
|---|---|---|
| became an edge | 4,182,344 | 81.9% |
| the sefer is not on the shelf | 594,660 | 11.6% — Sefaria catalogues it and has no Hebrew text for it |
| the address is not in the sefer | 323,817 | 6.3% |
| the citation resolved to nothing | 6,309 | 0.12% |
| an Otzaria line that is not a segment | 1,763 | a blank line, or past the end of the file |
| still ambiguous | **0** | and the queue for them is written down anyway |

Those six lines add up to 5,108,893 exactly. They have to: a row that is not in
one of them is a row nobody counted.

### The ambiguous ones, and why there are none left

There were 5,520, dropped rather than picked — a rate without a remainder, and
worse, a question thrown away. All of them turn out to be **one word**:

```
Meilah          bavli/meilah      addressed 2a:1, 3b:4 — dafim
                mishnah-meilah    addressed 1:1, 3:2  — perek and mishnah
```

A masechta of Gemara and a masechta of Mishnah with the same name, and 5,532
link endpoints that say `Meilah` and nothing else. The resolver is right to
refuse: `או"ח` means two seforim and so does this.

But the **address settles it**, and reading the address is not guessing. `Meilah
9b:3` is a place in the Bavli and is not a place in the Mishnah — the two are
addressed in different units, so almost every citation names exactly one of
them. 5,391 endpoints resolved that way; the rest name a place neither has, and
are now counted as a missing address rather than as a question.

The rule, stated so it can be argued with: **a candidate is eliminated only when
the shelf can refute it** — the work is here and the address is not in it.
A candidate whose work is *not* on the shelf is never eliminated, because
nothing here knows what is inside a sefer it does not have, and one of those
surviving keeps the whole thing a choice. Refuting needs evidence; an absent
sefer is not evidence about its contents. It also inherits the address lookup's
limits: where the lookup cannot find a real address, this reads it as a
refutation, which is why the 5,391 is **reported next to the import rate rather
than folded into it**.

And what nothing settles is no longer only counted. `corpus/links/unsettled.jsonl`
gets one line per citation, with every candidate and how often it came up — the
queue W23's repair UI reads. Today it is empty, which is the right outcome and
not a reason to delete the file: the next corpus update will not be.

Two more silent picks, found by re-running the import rather than by reading it:

- **The importer appended.** A run is many flushes, so each shard was opened in
  append mode — and so a *second* run added its edges to the first one's. Twice
  the graph, every commentary showing twice, no error. A shard is now replaced
  the first time a run touches it and appended to after that, which is what "a
  command someone else can run" has to mean.
- **A filename that names two seforim kept the first.** T4 resolves an Otzaria
  link target by filename, and `TitleIndex` held one work per key and let the
  rest fall out — so a collision sent every link in that file into whichever
  sefer the work index happened to list first. It now returns all of them and
  the caller declines to choose. On today's corpus this changed **no rows**:
  there are no collisions. It is fixed because the next import is not promised
  the same.

### What keeps two columns together

W9's acceptance is *scrolling the Gemara moves the Rashi column to the matching
ref*, and the whole of it is one question asked over and over: **given a segment
of one sefer, which segments of the other one sit against it?** There are three
answers and the second is the one that matters.

```
At(ids)     there, and exactly where
NoPlace     these two are related, and this line has nothing beside it
Unrelated   nothing joins these two seforim; the column does not move
```

Rashi does not comment on every line. A column that slid to the *nearest*
comment would show a reader Rashi on a different line — with the header still
naming the line they are on, and nothing anywhere saying it had moved. That is
rule 6 in the one place a reader would never think to check, so `NoPlace` exists
and the column stays put.

Two seforim follow each other only when something in the corpus says they are
related, and **neither thing is a resemblance**:

- **the corpus declares it.** Sefaria's schema for *Rashi on Berakhot* carries
  `base_text_titles: [Berakhot]`, and 5,150 works on this shelf say something
  like it about themselves. Once it is declared the addresses line up by
  construction — `Rashi on Berakhot 2a:1:3` is the third comment on
  `Berakhot 2a:1`, the base text's address with a level added — and reading that
  off is reading, not guessing;
- **or W8 imported an edge** between two of their segments.

Anything else and the panes are left alone, even though half the corpus is
addressed `1:1` and would line up beautifully. Guessing here is cheap to do and
invisible when it is wrong.

That declaration was not on the shelf before this order: `work.json` recorded a
title, categories, author and era, and not the sefer a commentary is *on*.
`girsa-import --metadata-only` re-reads the schemas and rewrites every
`work.json` without touching the five million segments — because a shelf that
has to be re-imported for one new field is a shelf nobody will ever add a field
to again.

### The mefarshim you read with, kept for a shelf

Issue #44 — *the Gedolah desk: one base text, any set of commentary classes
you choose, per corpus*. Most of it was already here. A commentary opens in a
column and keeps step; several open at once; a line with nothing on it says
so. What was missing is the part the issue is named for: **it did not
remember**. The columns were chosen on one sefer, so a reader who learns
Gemara with Rashi and Tosfos built that arrangement again on every masechta,
out of a list of forty.

Three decisions, and each is narrower than the word it answers.

**A class is a commentator, by the name the catalogue gives him.** *Rashi* on
Berakhos is one sefer and on Shabbos another, so what is kept cannot be a
sefer. It is `girsa_corpus::commentator::key_of` — the normalized author, the
key the register of commentators already groups people by, so `רש"י` and
`רש״י` are one man and nothing is matched on a title. On each sefer he is
looked up among the seforim the corpus places **on** it. The cost is stated
where it falls: a mefaresh the catalogue carries with no author is not a class,
because there is nothing to find it by on the next sefer except its title. It
still opens beside a sefer; it is not kept, and the strip names it as one that
was not.

**A corpus is a shelf.** The issue wants one set for Shas and another for
Tanach. This tree already has a word for that grouping, and it is the reader's
own: the bookcase, keyed so that moving or renaming a shelf does not break what
names it. Classes are kept under a shelf key and apply to everything beneath
it; where two shelves on the way up both keep some, the nearest decides, so
`סדר נשים` may differ from the rest of `בבלי` without a second mechanism. Which
shelf is the reader's to say — the box does not start on one unless the tab
already answers it. A rule that Tanach is one corpus and Halacha is three would
have been a list somebody typed.

**A lane that has nothing is said in two places, and neither is an empty
column.** AlHaTorah greys a lane, because its page is one unit wide. Here a
column is a pane with a sefer in it, so:

- a commentator with nothing **on this sefer** is a chip on the strip over the
  columns, struck and quiet, with the reason on it. He was asked for. A set that
  lost a member between Nedarim and Shabbos would read as a window that forgot.
  And he stays kept: pressing *keep* again on a sefer where he has nothing does
  not take him off the shelf — only a column the reader **shut** is given up;
- a column with nothing **on this line** stays where it is, as it always did,
  and now steps back: what it is showing is a comment on some other line, and it
  used to sit at full strength beside a line it does not speak on with two small
  words in the header to say so.

A sefer opens with its mefarshim **when a tab is made for it**. Asked for again
while it is open, it is gone to, and a column shut an hour ago stays shut. The
tab keeps its own copy of what it was opened with, so an arrangement named in
Elul does not open in Tishrei with different columns because of something kept
while reading another sefer.

What is kept is `personal/mefarshim.json` — yours, with no copy upstream, moved
aside rather than written over if it will not read. Which tabs were opened that
way is the session's, with the rest of the workspace.

**The word.** The issue says *desk*. That is taken: `Session::desks` are the
arrangements a reader names, `שולחנות` in the window. So the code says
`gedolah`, after the Mikraos Gedolos, and the window says *קבועים למדף* · *kept
for the shelf*.

**What it does not do.**

- **Nothing rides in the Source Packet.** The issue asks for the chosen set to
  travel with a citation so that it opens the right companions. That is a field
  on a cross-repository contract, which is a ruling and not a patch.
- **A commentator is one author string.** Two spellings the normalizer does not
  fold are two classes, and so are a man's own name and the name of his sefer —
  the Taz is kept as `דוד הלוי סגל` where the catalogue writes that. A reader
  thinks *the Taz*.
- **A shelf with something kept can only be forgotten from a tab that shows
  the strip** — a sefer with a mefaresh open beside it. There is no list of
  every shelf that keeps something.
- **The issue's fifth item is not touched**: nikud, te'amim, theme and fonts
  were already settings of the window; they are not settings of one tab.
- **None of it has been opened in the shell.** The decisions are held by
  tests on a shelf the importer built
  (`a_sefer_opens_with_the_mefarshim_kept_for_its_shelf.rs`), and the strip and
  the dimmed column by checks in a browser against a pretend shell. The two
  commands are type-checked and cross-checked, not run. And it has met the
  fixture shelf only: how the authors of a real catalogue fall into classes —
  how many mefarshim have none, how many men are written two ways — is not
  measured.

### Two things the window found that the tests had not

- **A segment id serialized two ways.** `SegmentId` derived its `Serialize`, so
  it went to the window as `{"work":…,"path":…,"ordinal":…}` while every id
  already on the page was the string `girsa:bavli/berakhot/2a:1#1`. Nothing
  errored; the Rashi column simply never moved, because nothing could match the
  two shapes. It is now written and read as the text it travels as, everywhere,
  and the hand-rolled adapter that did this for one struct is gone.
- **The corpus's text is not plain text.** Berakhot alone carries 43,890 `</i>`
  and 747 `<b>`, and shown raw the first line of Shas reads
  `<big><strong>מאימתי</strong></big> קורין את שמע`. Stripping the tags is the
  other easy answer and it costs the dibur hamatchil, which is how you see where
  one Rashi ends and the next begins. So a segment is split into **runs** — text
  and how it is set — and the window builds elements from them. Corpus text is
  never put into the page as markup.

### The shelf: one taxonomy over two corpora

The corpus does not have a taxonomy. It has two. Sefaria files an acharon on the
Gemara under `Talmud/Bavli/Acharonim on Talmud`, in English; Otzaria files one
under `תלמוד בבלי/אחרונים`, in Hebrew. Both are right about their own download
and **neither is a shelf** — side by side they make a reader know which of two
corpora his sefer came from, which is the one thing the union was built to stop
mattering. So there is one shipped taxonomy, in Hebrew, and both vocabularies
are mapped onto it by three rules:

- **a prefix table** takes the first category, sometimes the first two, onto a
  top shelf: `Talmud/Bavli` and `תלמוד בבלי` both become `תלמוד/בבלי`;
- **`X on Y` loses its `on Y`** where `Y` names the shelf it is already under —
  `Acharonim on Talmud` is *the acharonim*, said twice, and the second saying is
  the whole of what kept it off Otzaria's `אחרונים`;
- **a term table** translates what is left, and **anything not in it is carried
  through exactly as the corpus wrote it.**

That last rule is why the shelf has `חסידות/Early Works` and
`תוספתא/Lieberman Edition` on it. `Early Works` there means the first
generations of chasidus, and `ראשונים` would file the Maggid of Mezritch with
the Rishonim; a category nobody has a Hebrew name for is shown in the corpus's
words rather than in a guess at them, and since any shelf can be renamed with a
double-click, a bad default costs one drag rather than a wrong label forever.

`cargo run -p girsa-app --bin girsa-shelf -- corpus personal` prints the whole
of it and the line that matters is the last one:

```
 תלמוד                           2141
   בבלי                            1624
   ירושלמי                          517
 …
 אחר                                2

15 shelves · 7189 seforim counted of 7189 on the shelf
```

**7,189 counted of 7,189.** A sefer on no shelf is a sefer that is on the shelf
and cannot be browsed to, and nothing anywhere would have said so — so the sum
is asserted, against the real corpus, in a test and in the tool.

`תלמוד/בבלי/אחרונים` holds **717** seforim, from both corpora, which is the
merge working. And `אחר` holds exactly **2**: `הודעה חשובה` and
`עריכת ספר באוצריא` — Otzaria ships its own about-box and a notice as works, and
W7 imported them as seforim because at import they are two more `.txt` files.
They are not deleted. They are on a shelf a reader can see, which is what `אחר`
is for.

`spec.md` §5 names seven shelves — *Tanach / Shas / Halacha / Machshava /
Chassidus / Responsa / yours*. The corpus does not fit in seven: משנה, תוספתא,
מדרש, מוסר, קבלה, תפילה and בית שני are each hundreds of seforim that would
otherwise be filed under something they are not. Sixteen ship, and the last two
are `שלי` and `אחר`.

### The arrangement is a file of yours

*The shipped taxonomy is a default, not a fact* (§5), and the whole of what
makes that true is `personal/shelf.json`. Move a sefer, move a shelf, rename
one, pin one to the front, make one: every edit writes that file and **nothing
writes to the corpus** — the same rule as corrections (§7.1) and link
judgments (§8.3), for the same reason, and a test fingerprints every byte under
`corpus/` before and after a pile of edits to keep it true.

Two things it is keyed to, and neither is a position:

- a **work** by its slug, so that `girsa-import` rewriting all 7,189 catalogue
  records leaves your filing where you put it;
- a **shelf** by the key the taxonomy derived for it — `תלמוד/בבלי` — which it
  **keeps wherever it is dragged to.** A key that moved with the shelf would
  break every other edit that named it. Titles are display, keys are identity,
  and the two are allowed to disagree: that is what renaming a shelf means.

An edit naming a sefer the shelf does not have is **kept**, not dropped. It
costs a line of JSON and it is the difference between a shelf that survives a
corpus update and one that quietly forgets what you did to it.

Three refusals worth naming, because each of them is a way a shelf could lose a
sefer without saying so:

- **a shelf cannot be put inside itself**, or inside its own child. Refused, not
  repaired — the reader has hold of one end of it and knows what they meant.
- **a hand-edited loop does not take the seforim with it.** `shelf.json` is a
  text file and can be made to say `a` hangs under `b` and `b` under `a`;
  neither would be reachable from any root and everything on them would be gone
  from the tree. A shelf in a loop is stood at the top instead.
- **an arrangement file that will not parse is moved aside, never overwritten.**
  It is the only copy of somebody's filing; the shipped shelf is shown and the
  window says what happened and where the file went.

### Your own material

A `.txt`, `.docx` or `.pdf` dropped on the window becomes a sefer — spec.md §5's
*not an onboarding step, not a second-class attachment*. It goes through the
same door as Shas: parsed into segments, **every one given a permanent id**, and
written as the same `work.json` + `segments.jsonl` every other work is. It is on
`שלי`, it can be filed anywhere, it opens in a pane, and the picker finds it.

It is catalogued in `personal/works/index.jsonl` and **not** in the corpus's,
for one reason: the importer truncates the file it owns, so a sefer of yours
filed in it would be gone at the next corpus update with nothing to say so.

Three places it is deliberately not clever:

- **a scan has no words.** A PDF becomes one segment per page and **no text at
  all** until it is OCR'd (W26). A parser that does not know the font's encoding
  would put invented Hebrew into a sefer, permanently, under a real segment id.
  §9.7 already says what to do instead: the page is addressable and citable, and
  search says *not searchable yet* rather than quietly returning nothing.
- **a heading is one Word was told about.** `w:pStyle`, and nothing reads a line
  and decides it looks like a heading.
- **a byte the code page does not define stays visible.** A Hebrew `.txt` off a
  Windows machine is usually windows-1255 and is not a UTF-8 string at all, so
  it is decoded with the code page written out — and an undefined byte becomes
  `U+FFFD` rather than a plausible letter. The work records which encoding was
  used, because a reader looking at a mangled word deserves to see what it was
  read as. A file off DOS is the same promise from the other side: CP862 keeps
  the alphabet at `0x80..=0x9A`, where windows-1255 has curly quotes, dashes
  and an ellipsis, so `ספק` read as Windows was `'"—` with no `U+FFFD` to say
  so. It is read as `cp862` when DOS's letters, counted only where two stand
  together, outnumber both Windows's letters and the Latin ones. What that
  does **not** do is turn a line round: a good many DOS files keep Hebrew in
  the order it was drawn on the screen, and such a file arrives with the right
  letters and every word backwards. It is **said, not mended** — the five
  final letters close a word, so a file in which more words open on one than
  close on one is read from the wrong end, and the work's edition says *in the
  order the screen drew it, so every word is backwards*. Turning it round
  needs to know which runs were numbers and where a bracket was mirrored, and
  a wrong guess there is a sefer rearranged under permanent ids.

Two seforim of yours with one name are two seforim: the second is minted a new
slug rather than landing on top of the first, whose ids are permanent and
already anchored to.

### One index, and what is deliberately not in it

Five million segments, indexed by `girsa-hebrew` wearing tantivy's tokenizer
trait. Not *"the same rules as"* the query bar — the same function. Two
implementations of what a Hebrew word is would fail the way this system fails
worst: the reader is told the sefer does not contain a line that is printed in
front of them.

```
$ girsa-index build index corpus
  works              7189
  segments           5000545
  of which headings  356638
  wordless           1241   (empty headings, and scans not yet OCR'd)
  in the index       5000545
  took               248s  (20203 segments/s)
  on disk            3.6 GB
```

`in the index` is checked against `segments` and the run exits non-zero if they
differ. An index one sefer short is indistinguishable, from a search box, from a
corpus that does not contain the passage.

Nikud comes off here and in every mode, with no toggle (spec.md §9.1) — so a
bare query finds the pointed page, and the highlight still lands on the pointed
word:

```
$ girsa-index phrase index משעה שהכהנים נכנסים לאכול בתרומתן
girsa:bavli/berakhot/2a:1#1  [text]
  <big><strong>מֵאֵימָתַי</strong></big> קוֹרִין אֶת שְׁמַע בָּעֲרָבִין? [מִשָּׁעָה] [שֶׁהַכֹּהֲנִים]
  [נִכְנָסִים] [לֶאֱכוֹל] [בִּתְרוּמָתָן]. עַד סוֹף הָאַשְׁמוּרָה הָרִאשׁוֹנָה…
```

**And nothing else was done to the words.** No peeled prefixes, no expanded
abbreviations, no roots: `שבת` does not find `ובשבת`, and a test asserts it.
That is not a limitation to be outgrown, it is what makes the rest possible —
if widening were baked in at import there would be no literal index left for
Torat Emet to default to (spec.md §9.3), and §9.6's *[try other forms — 7]*
could not show the count before the click, because the widened and unwidened
result sets would be the same set. The widening is W13's, applied by a reader
who asked for it.

The index is a **rebuildable cache** and it says what rules it was built under:

```
$ cat index/girsa-cache.json
{"schema_version":1,"normalizer_version":1,"ref_scheme":"girsa"}

$ girsa-index words index מאימתי         # after editing that 1 to a 0
the index at index cannot be trusted: built under schema 1 / normalizer 0 /
refs girsa; this build wants schema 1 / normalizer 1 / refs girsa
```

That refusal is the whole reason the file exists. A stale index does not
error — it silently returns less, which looks like an answer. Rebuilding costs
four minutes; reading it anyway costs the search box's credibility.

### What you typed is what was searched for

Torat Emet is the default mode, and its promise is that one sentence. The
operators are the ones that get used in learning, and each is a thing you turn
on — never something that happens to your query while you are not looking:

| | on the whole shelf |
|---|---|
| `קדש` | **31,483** segments — the word |
| `--contains קדש` | **301,910** — `המקדש`, `ויקדשהו` |
| `--letters קדש` | **577,637** — `קידוש` as well: ק then ד then ש |
| `--phrase יתגבר כארי` | **63** — one after the other |
| `--near 5 יתגבר כארי` | **69** — within five words, in either order |

Every query carries a **plan**, and the plan is the acceptance of W12: for any
input, `plan.words` is what was typed with the nikud off, and in the plain case
`plan.patterns` is the same list again — no `.*`, no alternation, nothing that
could reach a different word. The result header prints it, so what a reader is
told they searched for is read out of the thing that was actually run:

```
$ girsa-index find index --near 5 יתגבר כארי
searched for: the words יתגבר כארי, within 5 words of each other
69 in 5000545 segments · showing 69
```

Two places it refuses rather than approximates, both for the same reason —
a partial answer here is indistinguishable from a complete one:

- **within X words, in any order** is the union over orderings, one exact query
  each. Past five words that is more orderings than is reasonable, so it says
  so and points at the in-order chip instead of quietly checking some of them.
- **`--contains` inside a phrase** expands to every word matching the pattern,
  and there is a ceiling. Past it: *"those letters match more than 16384
  different words — narrow them, or drop the proximity"*. Not the first 16,384.

Order-free proximity is worth one more line, because the obvious implementation
is wrong. Tantivy's slop is a budget that lets terms reorder at a cost, so a
single query with slop 2 matches *"two words apart in order"* **and**
*"reversed and adjacent"* — a window the reader did not ask for. Asking each
ordering separately, at exactly the distance requested, and taking the union is
the same thing said precisely.

### Five modes, and what each one promises

spec.md §9.3 names five and the promises are not the same promise, which is the
point of having five rather than a setting:

```
$ girsa-index find index corpus יתגבר כארי
searched for: the words יתגבר כארי, anywhere in a segment
79 in 5000545 segments · showing 79
```

| mode | and what it will not do |
|---|---|
| **Torat Emet** | what you typed. On a zero it **offers** the ladder and applies nothing |
| **Smart** | widens, and says what it widened, with the literal query as the undo |
| **Regex** | whole words, no hand-holding — and **nothing** offered on a zero |
| **Citation** | a mareh makom, and never a near-miss presented as a place |
| **Instruments** | gematria · rashei tevot · sofei tevot · atbash · dilug |

Regex refuses three patterns rather than running them, and each one would
otherwise return nothing for ever while looking like an honest empty result —
in the mode whose whole contract is that an empty result means the corpus does
not say it. A pattern carrying **nikud**, one carrying a **final letter**, and
one that is **anchored**:

```
$ girsa-index find index corpus --regex "^קדש$"
`^קדש$` is anchored, and a pattern here is matched against the whole of a word,
so `^` is already implied — write `קדש`
```

The third is the interesting one. `^…$` means nothing here — a pattern is
already matched against the whole of a word — and tantivy answers it with a
parser error about empty match operators. Stripping the anchors would change no
result at all, and it is still not done: it would be the engine editing a
pattern somebody wrote, in the one mode that promises it does not.

Citation has three answers and only one of them is a jump:

```
$ girsa-index find index corpus "@Meilah"
Meilah could be 2 places
  girsa:bavli/meilah      →  קׇדְשֵׁי קָדָשִׁים שֶׁשְּׁחָטָן בַּדָּרוֹם – מוֹעֲלִין בָּהֶן…
  girsa:mishnah-meilah    →  קָדְשֵׁי קָדָשִׁים שֶׁשְּׁחָטָן בַּדָּרוֹם, מוֹעֲלִים בָּהֶן…

$ girsa-index find index corpus "@ברכות צט."
ברכות צט. is not a place on this shelf
  [bavli/berakhot] is on the shelf and has no 99a — open the sefer?
```

That second line is the whole mode. `ברכות צט.` parses perfectly, resolves
perfectly, and there is no daf 99 — so it opens nothing and offers the sefer. A
near-miss here does not look like an error: it resolves, it opens a page, and it
is the wrong page, and if it is copied into a Ksav document it is wrong in a
printed sefer.

**A candidate is eliminated only when the shelf can refute it.** W8 settled that
rule for the link graph and this is the same rule in the same words: `או"ח`
naming a sefer we do not have is not refuted by our not having it, so it stays a
choice. Picking the one that happens to be downloaded would be choosing by
what is on the disk rather than by what was written.

### Two of the instruments are not index questions, and say so

Gematria and atbash are. Gematria adds up **every distinct word in the index**
once and searches for the ones that came to the number, which is a different
thing from a list somebody wrote:

```
$ girsa-index find index corpus --instrument gematria 611
searched for: words that come to 611
1407 words of the corpus: אאגרות אאתרוג אבולוציונית אבזרתא … and 1395 more
285191 in 5000545 segments
```

Notarikon and dilug are not, and they are **refused by name** rather than
approximated with something an inverted index happens to be able to do:

- a **dilug** runs through the letters of a sefer and pays no attention to where
  words or segments end;
- a **notarikon** looks like an index question and is not. `מקאש` is four
  one-letter patterns — `מ.*`, `ק.*`, `א.*`, `ש.*` — and on this corpus each of
  them matches more distinct words than a phrase query will hold, so the index
  answers it with a refusal about postings lists. True, and useless.

Both are read off the text instead, and both are bounded by **the scope chip**
rather than by a ceiling nobody chose. Over the whole shelf they say which sefer
they need; over one, they read it:

```
$ girsa-index find index corpus --instrument rashei --in bavli/berakhot מקאש
searched for: words whose first letters spell מקאש
read through 1 sefer of text, not the index
4 in 5000545 segments

girsa:bavli/berakhot/2a:1#1
  <big><strong>[מֵאֵימָתַי]</strong></big> [קוֹרִין] [אֶת] [שְׁמַע] בָּעֲרָבִין?…
```

That first line is there because of one thing the scan has to know: **a tag is
not a word.** The corpus stores it as
`<big><strong>מֵאֵימָתַי</strong></big> קוֹרִין`, so tokenized as it stands there
are two words called `strong` and `big` standing between the first word of Shas
and the second, and the notarikon a reader can plainly see is not found. Only
words written in Hebrew letters count as words here; on the page the tags are
invisible and those four words do stand together, which is what the instrument
is about.

### The chips, and the sigils that teach them

spec.md §9.5: *nobody should ever have to learn a syntax* — and *typing a sigil
flips the matching chip, so the power syntax teaches itself*. Both halves, and
the acceptance is that they are **the same search**:

| typed | the chip it flips |
|---|---|
| `"יתגבר כארי"` | one after the other |
| `*קדש*` | the word contains these letters |
| `~קדש` | these letters, in this order |
| `~5` | within 5 words of each other |
| `/מאימת./` | Regex |
| `@ברכות ב.` | Citation |
| `=613` | Instruments — gematria |

A sigil is taken **off** what is searched for and put **on** a chip, so what is
on the screen is what was searched for. The chip then shows the sigil beside the
setting, which is how the syntax actually teaches itself: you click it once and
see what you could have typed. And a sigil never touches a chip it did not name
— a reader who narrowed to the Bavli by clicking a facet does not lose it by
typing a quotation mark.

### The facets, and the promise on every row

§9.8 wants five, with counts, each one click to narrow or exclude. The counts
are taken over the **whole** result set, from the same built query the hits came
from — not over the page, which would change as a reader scrolled and would be a
measurement of nothing:

```
$ girsa-index find index corpus --size 3 יתגבר כארי
79 in 5000545 segments · showing 3 · page 1 of 27
…
narrow by:
  shelf      חסידות 26 · הלכה 22 ·   שולחן ערוך 10 · מוסר 9 ·   אחרונים 9
             … and 54 more
  era        אחרונים 49 · no era recorded 26 · אמוראים 2 · מחברי זמננו 1 · ראשונים 1
  author     אליעזר פאפו 6 · נתן שטרנהרץ 5 · חיים דוד אזולאי 4 · צדוק הכהן רבינוביץ 4
  sefer      פלא יועץ 6 · ליקוטי הלכות 5 · כף החיים על שולחן ערוך אורח חיים 3
  link type  references 29 · comments-on 25 · quotes 2
```

**The number on the row is the number clicking it gives you** — the ladder's
promise, one section on, and asserted for every row of every dimension rather
than for a sample:

```
$ girsa-index find index corpus --shelf חסידות     יתגבר כארי   →  26
$ girsa-index find index corpus --linked comments-on יתגבר כארי →  25
$ girsa-index find index corpus --not-shelf חסידות  יתגבר כארי  →  53
```

Four things the column is careful about, each of which is a way a facet could
lie quietly:

- **two clicks narrow twice.** A scope is one clause per click and a hit has to
  satisfy all of them. The first shape of this was a set of slugs that each
  click added to — so narrowing to `תלמוד` and then to `ראשונים` gave *either*,
  which is a **widening** with a narrowing's label on it. The test caught it and
  the type changed.
- **`no era recorded` is a row.** 2,377 of the 7,189 works have no era in either
  corpus, and a column listing only the five real eras would hide a third of the
  library behind something that looked complete.
- **shelf rows nest and say how deep they are.** `תלמוד` and `תלמוד/בבלי` are
  both rows, so the column does not add up to the total and is not meant to —
  flattening to top shelves answers *which shelf* and never *which part of it*.
- **hits in seforim the catalogue does not have are counted out loud**, because
  otherwise the three derived facets are short by that many and nothing says so.

Three of the five — shelf, era, author — are not facts about a segment at all
but about the sefer it is in, so they are added up through the catalogue rather
than indexed. That is why correcting an author's dates costs a `girsa-import
--metadata-only` and not a re-index of five million segments. And the shelf they
group by is **the same `girsa_corpus::taxonomy` the bookcase browses by**,
including the reader's own arrangement: a sefer on one shelf in the tree and
another in a result list would be two answers to one question.

### The link facet needed the graph turned round

The other two facets are columns of the index, and one of them did not exist.
spec.md §8.2 stores an edge **once, in the direction it was written**, and W8
put each one in the shard of the work it points *from* — so Berakhot's own shard
holds the handful of edges Berakhot makes, and the millions that land **on** it
are scattered across every shard in the corpus. Answering *what kind of link
touches this segment* per query would mean reading all 691 MB of the graph to
draw one row.

So the graph is walked once and each end of each edge is written into the file
of the work it lands in:

```
$ girsa-link-types corpus
  shards read        5790
  edges              4182344
  rows               3637528   (both ends of each)
  took               98s
```

4,182,337 — W8's number exactly, walked from the other side. What it costs sits
beside the edges as `touching.bits`: **one 16-bit mask per segment in reading
order**, 9.7 MB for the whole shelf and 8,370 bytes for Shulchan Arukh, Orach
Chayim's 4,171 se'ifim.

It was `touching.jsonl` until 6 August — one JSON row per `(endpoint, type)`
carrying the list of every sefer at the other end, **448.7 MB over 6,268
files** — and its one consumer destructured that list away to produce nine bits
per segment. Orach Chayim's was 3.95 MB to say 4,171 numbers. The `w` list
existed so a phone reader could ask *which of my mefarshim speak here* without
reading `inbound.jsonl`; W28's landing index has since made that a seek into
4,171 places rather than a walk over 159,273 rows, so the 472× file was paying
for a read that no longer happens.

It is a cache: delete it and run the tool again. What is **not** allowed is an
index reading its absence as a zero, so the index writes down whether it had it:

```
$ cat index/girsa-build.json
{"works":7189,"segments":5000545,"link_types":true}
```

Without that file the link facet says *not built* rather than showing an empty
column. *Nothing here is commented on* and *nobody worked out what is commented
on* are different statements, and a column of zeros says the first while meaning
the second — which is exactly the silent gap §9.7 forbids one facet over.

A mask is **positional**, which is a hazard the anchor-keyed file it replaced did
not have: a stale anchor file is merely short, and a stale mask lights up the
wrong lines. So every file names the segmentation it was built for — a count and
a fingerprint of the ids — and the index build **refuses** one that does not
match, per work, by name, with the command to run. That is
`girsa-lane/src/vectors.rs`'s rule borrowed one directory over:
*the same model at a different width is also another model.*

Adding the column bumped the index's schema to 2, which is what the stamp is
for: the old index was refused rather than read, and rebuilt. It cost time —
**1,215s against W11's 248s**, because the build now reads 964 MB of graph
alongside the text — and 3.5 GB on disk, and both are the price of a facet that
is a count rather than an estimate.

### A word, and what it wears

*Added 28 November 2026, with #17.*

The ladder could reach letters in front of a word and had nothing for letters
behind it. `מלך` found `וכשהמלך`; `כתב` did not find `כתבו`, in the offers on a
zero or in Smart, which is the mode whose sentence in spec.md §9.4 is *"43
results — 12 match other forms of כתב"*. On the 28-work test shelf:

```
$ girsa-index find index corpus דבר
searched for: the words דבר, anywhere in a segment
0 in 65 segments · showing 0

  [other endings — 1]   --rung endings

$ girsa-index find index corpus --smart אמר
searched for: אמר (or …אמר… in any spelling, אמר with gershayim), anywhere in a segment — other forms, other endings, other spellings, without gershayim, expand abbreviations
6 results — 4 match other forms (other forms, other endings, other spellings, without gershayim, expand abbreviations)
  [אמר] יצחק בן יהודה אברבנאל
  [אָמַר] רַבִּי אֱלִיעֶזֶר שָׁלֹשׁ מִשְׁמָרוֹת הָוֵי הַלַּיְלָה
  יָצְאָה בַּת קוֹל [וְאָמְרָה] מַה לָּכֶם אֵצֶל רַבִּי אֱלִיעֶזֶר
  וַחֲכָמִים [אוֹמְרִים] עַד חֲצוֹת
  בראשית - יש [אומרים] כי בי"ת בראשית משרת
```

The one offered is `דִּבְרֵי`. Before this the second answered two.

**The endings are a table, and it is not morphology.**
`girsa_search::endings::ENDINGS` is a closed list written out from the
paradigms — number and gender, whose, who did it, and the Gemara's own — and
the index is asked for *the typed word, whole, followed by one of them*. It
does not know that `כתב` is a verb or that the `ת` of `שבת` belongs to the
word, so `שב` with endings shows `שבת`, the way `משה` with its prefixes peeled
shows `שה`. §9.4's ruling stands and the root rung is still named and not
built. Otzaria ships an expansion table for this and it was not read; the
licence on it is personal-use.

**Three floors, because Smart applies this without being asked.** The word in
front of an ending is the whole typed word, so `חי` does not match inside
`אחיו`. An ending of one letter is put on and never taken off: seven single
letters are endings and most words end in one, so taking them off answers
`שלום` with every `שלו` and `היום` with every `היו`. And what is left after
taking an ending off is at least three letters, because `עלינו` really is `על`
+ `ינו` and the two-letter words are the particles. The last two each have a
row in the mutation table.

**The spellings are one rule now, and it was one letter.** `girsa_hebrew`'s
rung puts one `ו` or `י` in, or takes one out, and each result is a word of its
own: `דבר` reached `דיבר` and never `דיבור`, `קידושין` never reached `קדשין`.
`girsa_search::spellings` says the whole of it — *between the first letter and
the last, any `ו` or `י` the word has may be left out, and where two letters
meet one more may be written in* — as one pattern. It will not turn one into
the other (`עיר` is not `עור`), and it will not make or take a word of two
letters: `יום` used to reach `ים`, and in a mode that applies the rung unasked
that was every sea on the shelf under a search for a day. That floor is the
one place the new rule is narrower than the old, and it has a mutation row.
Under *contains* the same pattern is looked for inside a word; under *letters*
the typed word's own `ו` and `י` stop being required, which is all that
operator had left to give.

**The three meet on one word.** A word wears its prefixes, its spelling and
its ending at once — `אוֹמְרִים` above is `אמר` with two of them, and
`והכוהנים` is `כהן` with all three. So where more than one of those rungs is
applied they are **one** alternative, `…אמר… in any spelling`, and not three
that each stop short. A typed word's own prefix and own ending come off
together as well: `ובספרים` reaches `ספר`.

**And that is what made a phrase askable.** Every alternative at a position
multiplies the exact searches a phrase costs, and the ceiling is 1,024. With
each spelling an alternative of its own, a word of four letters was eight of
them; three words under Smart were 576, and four were refused whatever they
were:

```
$ girsa-index find index corpus --smart --phrase "אמר רבי אליעזר שלש"
widening those words into all their forms would take 4032 exact searches (the limit is 1024) — narrow the query, or take one rung at a time
```

A word is three or four alternatives now — itself, one pattern, its
gershayim, and whatever was taken off it — and that phrase answers. Eight
words are still over, and say so.

What it is narrower than it sounds:

- **Not a root.** `כותב` and `כתבו` are reached from `כתב`; `נכתב` and
  `יכתוב` are not, because the letter in front is not one of the eight
  prefixes.
- **What is taken off a typed word is asked for as it stands.** `הכהן` reaches
  `כהן` and not `כוהנים`: a peeled stem is a guess — `משה` is not `מ` + `שה` —
  and putting prefixes and endings back on a guess compounds it.
- **The first and the last letter are never respelled**, so `אמר` does not
  reach `יאמר`. Issue #17's own example asks for that; a leading `י` there is a
  tense, not a spelling.
- **Without nikud a consonant cannot be told from a vowel letter**, so `מצוה`
  reaches `מצה`. It always did.
- **The window says it in its own words, and has not been seen saying it.**
  *6 תוצאות — 4 מהן בצורות אחרות של המילים (…)*, with *[רק כלשונן]* beside it,
  which is §9.4's *[exact form only]* and sets the mode back to the literal
  one. Until this the engine's English sentence was handed to the function
  that words refusals, and every Smart search — and every gematria, and every
  scan — was headed *the action failed* (FINDINGS.md F1). What crosses now is
  what happened (`girsa_search::bar::Note`) and the sentence is the window's.
  It is drawn in a browser against a pretend shell by `eyes`; the shell itself
  was not opened.
- **Measured on the test shelf only.** No corpus was on the machine this was
  built on, so how many more hits Smart returns on the real shelf, and what
  the wider pattern costs in time there, are not known.

### A word that was typed wrong

*Added 28 November 2026, with #17. Six modes, where the section above this
one counts five.*

Every rung of the ladder widens a word that was typed right. A reader who is
not sure whether it is `אליעזר` or `אליאזר` therefore had a zero in the literal
mode and a zero on every rung, and nothing on the screen to say what to do
next — the bare zero §9.6 is named against:

```
$ girsa-index find index corpus אליאזר
searched for: the words אליאזר, anywhere in a segment
0 in 65 segments · showing 0

  [match the root] is not built: …
  [a mistyped letter — 4]   --mistyped

$ girsa-index find index corpus --mistyped --phrase "רבי אליאזר"
searched for: רבי (or רבי with one letter mistaken) אליאזר (or אליאזר with one letter mistaken), one after the other
4 results — 4 with one letter mistaken
  עַד סוֹף הָאַשְׁמוּרָה הָרִאשׁוֹנָה דִּבְרֵי [רַבִּי] [אֱלִיעֶזֶר]
  אָמַר [רַבִּי] [אֱלִיעֶזֶר] שָׁלֹשׁ מִשְׁמָרוֹת הָוֵי הַלַּיְלָה
```

**A mode, because that is what #17 asks for and because it is a different
promise.** A rung says *the same word, in another form*. This says *another
word, one mistake from yours*. Smart applying it unasked would be the engine
deciding the reader cannot spell. So the reader says it — the chip reads
*אולי טעיתי באות*, *I may have a letter wrong* — and spec.md §16 has the
decision as 6c. That section is the one a change is supposed to stop and ask
about; the ruling here was delegated with the work and is written down so it
can be read and reversed.

**What a mistake is: two things, one a word.** A letter for one that *sounds*
like it — `א`/`ע`, `ב`/`ו`, `ח`/`כ`, `ט`/`ת`, `כ`/`ק`, `ס`/`ש`, `ס` for the `ת` an
Ashkenazi mouth says as one, and `א`/`ה` at the end of a word only — or two
neighbours the wrong way round. `tantivy` has a Levenshtein query that forgives
*any* letter in a line of code, and it is not used: one arbitrary letter of
three is a third of the dictionary, and nobody can predict it. A table can be
read. Otzaria's fuzzy mode also loosens how far apart the words may stand; here
that is a chip the reader already has, and the mode leaves it where it was set.

**Nothing else is forgiven with it.** No prefix, no ending, no spelling: a
mistyped `טורה` finds `תורה` and not `בתורה`. The word it found is marked on
the page, and typing it right in Smart is the next search.

**It is offered on a zero, and it is not a rung.** The literal mode prices it
beside the ladder — the `4` above is counted by the query the mode would run —
and applies nothing. Taking it sets the mode, in the window by the chip and on
a terminal by the flag, because that is a thing a reader can see and take
back; `Rung::ALL` is still nine and Smart still applies none of this. On its
own zero the mode offers nothing further.

Two things came with it that were not asked for. The window's line and
*[רק כלשונן]* are the same ones Smart has. And `girsa-index` only walked the
ladder when it had an offer on it, so a zero with nothing to offer printed
nothing at all — the sentence *nothing on the ladder would find it either* was
in the code and could not be reached.

What it is narrower than it sounds:

- **Sound, not sight and not fingers.** A letter missing, a letter doubled,
  `ד` for `ר`, the key beside the one meant: none of those is forgiven.
  `אליעסר` finds nothing — `ז` and `ס` are not one sound.
- **One mistake a word**, and words of two letters are forgiven none.
- **Five words *near* each other are refused**, with the count: every ordering
  times each word right or wrong. A phrase of ten, or any number anywhere in a
  segment, is not.
- **The table is one person's ear.** It was written from how the letters are
  said and has not been checked against what readers actually mistype.
- **Not seen in the shell, and not run on a real shelf.**

### One word, and every place it is said

*Added 28 November 2026, with #48.*

Not a sixth mode, because it is not a search. **Highlight a word and press
`Ctrl+Shift+A`** — *כל מקום שהמילה נאמרת* · *Every place this word is said* —
and two things happen: the word is lit wherever it stands in every sefer on
screen, and a column opens beside the reading with the count and the places.
On a terminal it is the same question:

```
$ girsa-index concordance index corpus כָּאֲרִי
כָּאֲרִי  —  ב־5 מקומות ב־5 ספרים — לפי ״כארי״
  מגן אברהם                    יתגבר [כארי] - עיין בזוהר
                               girsa:magen-avraham/1:1#1
  משנה ברורה                   יתגבר [כארי] - כלומר שיתגבר על יצרו
                               girsa:mishnah-berurah/1:1#1
  …
$ girsa-index concordance index corpus --in shulchan-arukh/orach-chayim כארי
כארי  —  במקום אחד בספר אחד
  שולחן ערוך, אורח חיים        יתגבר [כארי] לעמוד בבוקר לעבודת בוראו
                               girsa:shulchan-arukh/orach-chayim/1:1#1
$ girsa-index concordance index corpus כאריי
כאריי  —  אין בשום ספר
```

That is the fixture shelf, which is why the numbers are small. #48 records the
same word on a 5,000,847-segment index: 975 places in 457 seforim in a quarter
of a second.

**No second store.** The issue asked for a precomputed *form → every place*
map. The index's term dictionary already is one, so one term read out of it is
the map; a second copy would be a second thing to keep in step with the
tokenizer.

**It does not rank, widen or guess.** Every place matched the same form, so a
score would say one of them matters more. `כאריי` is one letter from five
places and answers zero: near matches counted as *the places this word is said*
are a wrong count that looks like a right one, and the ladder is what the search
is for. Two words are refused by name.

**The page and the list are two programs.** The list reads the index
(`girsa_search::concordance`). The marks on the page come from
`girsa_app::inside::said`, which scans the open sefer with the tokenizer the
index was built by and needs no index — so a fresh install lights the word
before `girsa-index` has run. The find bar looks *inside* words on purpose; this
must not, or the page would light `ויאמר` under `אמר` and show marks the list
does not have. `the_page_and_the_list_say_the_same_places.rs` holds the two to
each other for every word of every sefer on the fixture shelf — in `girsa-mcp`,
the only crate that has both sides.

**The word is read off the sefer, not off the page.** The page is a drawing: by
default it draws `אלקים` where the sefer says `אלהים`, and the index holds what
the sefer says. So the highlight is taken back to the segment
(`inside::written_at`) and the word is read there.

**Every place, and what that took.** #48's acceptance is *lists every
occurrence*, and the first version of the window half did not meet it for the
word the issue uses as its example. Three things were wrong, all found by
reading the commit back rather than by a test:

- *The list stopped at 500 with no way to the rest.* An answer is still at most
  500 places; it now says how many come before it, and asking again from where
  it stopped gives the next ones.
- *A cut list was not the first 500.* The bound was taken off the search's
  pages, which are ranked, and sorted afterwards — five hundred places with
  holes between them. Asked for two of the five places above, it listed the
  first and the fifth. Reading order is the sefer and then the place, and the
  index sorts by neither, so the seforim are walked in order by their counts —
  which the facets already take over the whole set — and only a sefer the
  stretch runs through has its places read, sorted and cut.
  `every_place_is_reached_by_walking_and_none_of_them_twice` walks 1,350 places
  through three seforim, indexed backwards and at uneven lengths so that neither
  insert order nor rank is reading order.
- *The page lit the first 500 places in a sefer and said nothing when it
  stopped* — so a reader in the second half of a long sefer saw a word unlit
  that the column counted, and a place opened past the five-hundredth landed
  with no word marked. `inside::said` hands back every place now: 38 ms and
  2 MB for a pretend sefer of 20,000 lines that says the word in every one.

And one that was not the acceptance but broke it in ordinary use: the find bar
and this lit words through **one** slot on the pane, so a `Ctrl+F` while the
column was open took the word off the page and closing the bar left it off.
Each holds its own places now; the bar's are over the word's while the bar is
open, and the word comes back when it closes.

What it is narrower than it sounds, as built:

- **A place is a line.** `אור` in Bereshis 1:3 is *one place* in the list and
  two marks on the page. The test above compares lines, not marks.
- **The list comes 500 places at a time.** Every place is reached, by pressing
  *more* (`--from N` on a terminal, `from` over MCP); nothing jumps to the
  middle of a long list, and a word the shelf says thirty thousand times is
  sixty presses from its last place. *In this sefer* is the short way.
- **The seforim are in the order of their slugs**, not the shelf's arrangement,
  and the sefer in front of the reader is not first.
- **One written form, not a root** — and the form is the index's, so a word
  that ends in a final letter is reported back folded: `שמים` is counted
  *by the form* `שמימ`.
- **Only the keyboard reaches it.** There is no button and no menu. On a page
  of a scan it answers *no sefer is open to find in*, which is the find bar's
  sentence and the wrong one.
- **It has never been opened in the shell.** The window's own code was run in a
  browser against a pretend shell (`app/tools/eyes.mjs`); the three commands
  behind it are type-checked and cross-checked by `tools/commands.mjs`, and no
  test runs them.

---

*← [Building it, and checking it](building-and-checking.md) · [The record](../the-record.md) · [The Ksav loop](the-ksav-loop.md) →*
