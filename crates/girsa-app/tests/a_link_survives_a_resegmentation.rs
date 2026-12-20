//! What the links panel does when the corpus moves under it.
//!
//! The last commit gave the reading pane a redirect table and said out loud that
//! the link graph did not use it. This is that half, and it is two failures
//! rather than one — they point opposite ways and only one of them was named:
//!
//! | upstream did | stored anchor | what a prefix test said | the truth |
//! |---|---|---|---|
//! | folded se'if 3 into se'if 2 | `#3` | nothing here | it is se'if 2's words now |
//! | inserted a se'if after 1 | `#1` | **this is your line** | it has never seen those words |
//!
//! The second is the dangerous one, and it is the one nobody wrote down. A
//! missing link is a reader noticing the panel looks thin. An invented link is
//! Girsa asserting a connection that nobody made, on a se'if that did not exist
//! when the comment was written — BUILDER.md rule 6 with the sign flipped.
//!
//! Both come from `Ordinal::child` having two callers that mean opposite things:
//! the oversized cutter carving `#1` up, and `mint_between` naming a se'if
//! inserted after `#1`. Both mint `#1.1`. What tells them apart is that **a cut
//! deletes its parent** — so this file re-imports a real work over itself and
//! asks the panel, rather than asserting the rule against a fixture that agrees
//! with it by construction.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};

use girsa_app::shelf::Shelf;
use girsa_corpus::era::Timeline;
use girsa_corpus::import::{ImportedWork, Previous, RawSegment, SegmentKind, Why};
use girsa_corpus::segment::SegmentId;
use girsa_corpus::work::{Source, Work};
use girsa_link::{Anchor, Edge, EdgeType, Method};

const SEFER: &str = "shulchan-arukh/orach-chayim";
const MEFARESH: &str = "mishnah-berurah";

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("girsa-resegment-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn a_work(slug: &str) -> Work {
    Work {
        slug: slug.to_string(),
        he_title: slug.to_string(),
        en_title: slug.to_string(),
        categories: vec!["Halakhah".into()],
        order: Vec::new(),
        source: Source::Sefaria,
        origin: PathBuf::new(),
        schema: None,
        author: None,
        era: None,
        comp_date: None,
        version: None,
        he_sections: Vec::new(),
        commentary_on: Vec::new(),
    }
}

fn seif(n: usize, text: &str) -> RawSegment {
    RawSegment {
        path: vec!["1".into(), n.to_string()],
        kind: SegmentKind::Text,
        text: text.to_string(),
    }
}

/// Write the catalogue both works appear in, so the panel can name the far end.
fn catalogue(root: &Path) {
    std::fs::create_dir_all(root.join("works")).expect("a works dir");
    let body: String = [SEFER, MEFARESH]
        .iter()
        .map(|slug| {
            let line = serde_json::to_string(&a_work(slug)).expect("serializes");
            format!("{line}\n")
        })
        .collect();
    std::fs::write(root.join("works/index.jsonl"), body).expect("a catalogue");
}

/// The catalogue again, with the two works dated so a chain can decide which
/// way time runs: the Shulchan Arukh is written before the Mishnah Berurah.
fn catalogue_dated(root: &Path) {
    std::fs::create_dir_all(root.join("works")).expect("a works dir");
    let body: String = [SEFER, MEFARESH]
        .iter()
        .map(|slug| {
            let mut work = a_work(slug);
            work.comp_date = Some(if *slug == SEFER {
                "1563 CE".to_string()
            } else {
                "1875 CE".to_string()
            });
            let line = serde_json::to_string(&work).expect("serializes");
            format!("{line}\n")
        })
        .collect();
    std::fs::write(root.join("works/index.jsonl"), body).expect("a catalogue");
}

/// Import the sefer, over whatever the last run left.
fn import(root: &Path, seifim: Vec<RawSegment>) -> ImportedWork {
    let previous = Previous::on_the_shelf(root, SEFER);
    let imported = ImportedWork::assemble_after(a_work(SEFER), seifim, &previous);
    girsa_corpus::import::write(root, &imported).expect("the sefer writes");
    imported
}

/// One outgoing edge, in the shard of the sefer it points from — which is where
/// the panel reads the outgoing half from (spec.md §8.2).
fn link_from(root: &Path, from: &SegmentId) {
    let mut writer = girsa_link::store::Writer::default();
    writer.push(&Edge {
        from: Anchor::point(from.clone()),
        to: Anchor::point(far_end()),
        edge_type: EdgeType::CommentsOn,
        method: Method::SefariaSeed,
        direction: girsa_link::Direction::NotRecorded,
        source_label: "commentary".into(),
    });
    writer.flush(root).expect("the shard writes");
}

/// The commentary's end of every link here.
///
/// At an ordinal nothing else in this file uses, because the gate in
/// `girsa_link::store` searches the whole row: a mefaresh sitting at `#1` would
/// admit its rows whenever a test stood on se'if 1, and the reanchor test below
/// would pass without the thing it is testing.
fn far_end() -> SegmentId {
    SegmentId::new(
        MEFARESH,
        vec!["1".into(), "500".into()],
        girsa_corpus::segment::Ordinal::root(500),
    )
}

/// The id of the se'if whose text is this, as the shelf has it now.
fn id_saying(imported: &ImportedWork, text: &str) -> SegmentId {
    imported
        .segments
        .iter()
        .find(|s| s.text == text)
        .map(|s| s.id.clone())
        .unwrap_or_else(|| panic!("no segment says {text}"))
}

/// What touches a place, asked the way the window asks it.
fn links_on(shelf: &Shelf, at: &SegmentId) -> usize {
    let sefer = shelf.read(SEFER).expect("the sefer opens");
    let standing = sefer.standing(at);
    girsa_app::touching(shelf, shelf.repairs(), &standing)
        .links
        .iter()
        .filter(|link| link.work == MEFARESH)
        .count()
}

#[test]
fn an_edge_onto_a_seif_upstream_folded_away_still_reaches_the_reader() {
    let root = scratch("merged");
    catalogue(&root);

    // Three se'ifim, and the Mishnah Berurah comments on the third.
    let first = import(&root, vec![seif(1, "אלף"), seif(2, "בית"), seif(3, "גימל")]);
    let third = id_saying(&first, "גימל");
    link_from(&root, &third);

    // Upstream folds se'if 3 into se'if 2. Nothing renumbers; the importer
    // records where the words went.
    let after = import(&root, vec![seif(1, "אלף"), seif(2, "בית גימל")]);
    let row = after
        .redirects
        .iter()
        .find(|row| row.from == third)
        .expect("the importer recorded where se'if 3 went");
    assert_eq!(row.why, Why::Resegmented);
    let merged = id_saying(&after, "בית גימל");
    assert_eq!(row.to, vec![merged.clone()]);

    // The trap this exists for: the old name is not an ancestor of the new one,
    // and never will be. Nothing about the *names* can find this.
    assert!(
        !Anchor::point(third.clone()).covers(&merged),
        "descent cannot express a merge, which is the whole reason for the table"
    );

    let shelf = Shelf::open(&root, &scratch("merged-personal")).expect("the shelf opens");
    assert_eq!(
        links_on(&shelf, &merged),
        1,
        "the comment on se'if 3 is a comment on the words, wherever upstream put them"
    );

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn the_chain_from_a_merged_seif_still_reaches_its_known_relation() {
    // The panel absorbed a re-segmentation through `Standing`; the chain walk
    // used to decide "is the other end near me" by prefix descent alone, so a
    // merge upstream was silently mis-followed by the very feature built to
    // survive it (Lamdan 1). The first hop of the walk is the same live
    // segment the panel stands on, so it is now resolved by the same
    // `Standing`, and this asserts the hop survives a real re-import.
    let root = scratch("chain-merged");
    catalogue_dated(&root);

    let first = import(&root, vec![seif(1, "אלף"), seif(2, "בית"), seif(3, "גימל")]);
    let third = id_saying(&first, "גימל");
    link_from(&root, &third);

    let after = import(&root, vec![seif(1, "אלף"), seif(2, "בית גימל")]);
    let merged = id_saying(&after, "בית גימל");
    let row = after
        .redirects
        .iter()
        .find(|row| row.from == third)
        .expect("the importer recorded where se'if 3 went");
    assert_eq!(row.to, vec![merged.clone()]);

    let personal = scratch("chain-merged-personal");
    let shelf = Shelf::open(&root, &personal).expect("the shelf opens");
    let timeline = Timeline::across(&root, &personal).expect("the catalogue reads");
    let names = girsa_app::Names::new(
        &shelf,
        Some(&timeline),
        girsa_app::session::Language::Hebrew,
        girsa_cite::CiteStyle::HebrewFull,
    );
    let mut graph = girsa_link::chain::Graph::new(&root, &timeline, shelf.repairs());
    let sefer = shelf.read(SEFER).expect("the sefer opens");
    let standing = sefer.standing(&merged);
    let chain = girsa_app::chaining::walk(
        &mut graph,
        &names,
        &merged,
        girsa_link::chain::Direction::Forward,
        girsa_link::chain::Limits::default(),
        &standing,
    );

    assert!(
        chain.hops.iter().any(|hop| hop.work == MEFARESH),
        "the Mishnah Berurah, filed under the old name of these words, is still a hop from them"
    );

    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&personal);
}

#[test]
fn an_edge_does_not_leak_onto_a_seif_upstream_inserted_beside_it() {
    let root = scratch("inserted");
    catalogue(&root);

    // Two se'ifim, and the Mishnah Berurah comments on the first.
    let first = import(&root, vec![seif(1, "אלף"), seif(2, "בית")]);
    let one = id_saying(&first, "אלף");
    link_from(&root, &one);

    // Upstream inserts a se'if between them. `mint_between` has to name it
    // something that sorts between `#1` and `#2`, and the only such name is a
    // child of `#1`.
    let after = import(&root, vec![seif(1, "אלף"), seif(2, "חדש"), seif(3, "בית")]);
    let inserted = id_saying(&after, "חדש");
    assert_eq!(after.continuity.minted, 1, "one name was minted");
    assert!(
        one.covers(&inserted),
        "and it is spelled like a piece of se'if 1 — {inserted} — which is the trap"
    );
    assert!(
        !after.redirects.iter().any(|row| row.from == one),
        "se'if 1 kept its name and its words; nothing was redirected away from it"
    );

    let shelf = Shelf::open(&root, &scratch("inserted-personal")).expect("the shelf opens");
    assert_eq!(
        links_on(&shelf, &inserted),
        0,
        "the Mishnah Berurah has never seen this se'if — it did not exist when the comment was written"
    );
    assert_eq!(
        links_on(&shelf, &one),
        1,
        "and the comment is still on the se'if it was actually made about"
    );

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn an_edge_onto_a_seif_this_importer_cut_up_reaches_every_piece() {
    // The case that always worked, kept here so that fixing the two above cannot
    // quietly break it: a cut *does* hand its name to its pieces, because a cut
    // takes the parent off the shelf. Same dotted name, opposite answer.
    let root = scratch("cut");
    catalogue(&root);

    let sentence = "מאימתי קורין את שמע בערבית משעה שהכהנים נכנסין לאכול בתרומתן: ";
    let mut long = String::new();
    while long.chars().count() < 60_000 {
        long.push_str(sentence);
    }
    let imported = import(&root, vec![seif(1, "אלף"), seif(2, &long)]);
    assert!(imported.oversized.split > 0, "the fixture was actually cut");

    let parent = imported
        .redirects
        .iter()
        .find(|row| row.why == Why::Cut)
        .expect("the cut was recorded");
    link_from(&root, &parent.from);
    assert!(
        !imported.segments.iter().any(|s| s.id == parent.from),
        "and the parent is not a segment any more, which is what makes it a cut"
    );

    let shelf = Shelf::open(&root, &scratch("cut-personal")).expect("the shelf opens");
    for piece in &parent.to {
        assert_eq!(
            links_on(&shelf, piece),
            1,
            "an anchor on the parent names {piece}, because these are its words"
        );
    }

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_link_you_moved_by_hand_is_not_lost_by_the_thing_that_skips_rows() {
    // The panel no longer builds an `Edge` out of every row in a shard — it
    // gates them as text first, because 63 of Orach Chayim's 159,273 inbound
    // rows are wanted and the other 159,210 cost three allocations each.
    //
    // `Repair::Reanchored` is what makes that dangerous. It puts an edge
    // somewhere its stored ends do not mention, so a gate reading only the
    // stored text would skip the row and the link would vanish — and it would
    // be a link the reader moved there themselves, which is the worst thing in
    // the corpus to lose silently.
    let root = scratch("moved");
    let personal = scratch("moved-personal");
    catalogue(&root);

    let imported = import(&root, vec![seif(1, "אלף"), seif(2, "בית"), seif(3, "גימל")]);
    let third = id_saying(&imported, "גימל");
    let first = id_saying(&imported, "אלף");
    link_from(&root, &third);

    let shipped = Edge {
        from: Anchor::point(third.clone()),
        to: Anchor::point(far_end()),
        edge_type: EdgeType::CommentsOn,
        method: Method::SefariaSeed,
        direction: girsa_link::Direction::NotRecorded,
        source_label: "commentary".into(),
    };

    // Nothing moved yet: the link is on se'if 3 and se'if 1 is not its business.
    let shelf = Shelf::open(&root, &personal).expect("the shelf opens");
    assert_eq!(links_on(&shelf, &third), 1);
    assert_eq!(links_on(&shelf, &first), 0);
    drop(shelf);

    // The reader says the corpus put it in the wrong place.
    let (mut repairs, trouble) = girsa_link::repair::Repairs::open(&personal);
    assert!(trouble.is_empty(), "{trouble:?}");
    repairs
        .reanchor(
            &shipped,
            Anchor::point(first.clone()),
            Anchor::point(far_end()),
            "the test",
        )
        .expect("the layer takes it");

    let shelf = Shelf::open(&root, &personal).expect("the shelf reopens");
    assert_eq!(
        links_on(&shelf, &first),
        1,
        "the link is where the reader put it, and the gate let its row through"
    );
    assert_eq!(
        links_on(&shelf, &third),
        0,
        "and it is no longer where the corpus had it"
    );

    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&personal);
}

// The other end (#45). Everything above stands on the words that moved. A
// quotation is read from the far side: the reader is in the sefer that quotes,
// and the row in the panel says where the quoted words are.

/// Put a second work on the shelf as it stands, with one paragraph.
fn the_mefaresh(root: &Path) -> SegmentId {
    let raw = vec![RawSegment {
        path: vec!["1".into(), "1".into()],
        kind: SegmentKind::Text,
        text: "כתב המחבר".into(),
    }];
    let imported = ImportedWork::assemble_after(a_work(MEFARESH), raw, &Previous::none());
    girsa_corpus::import::write(root, &imported).expect("the mefaresh writes");
    imported.segments[0].id.clone()
}

/// A quotation of a place in the sefer, filed in the shard of the work that
/// quotes it.
fn quote(root: &Path, from: &SegmentId, of: &SegmentId) {
    let mut writer = girsa_link::store::Writer::default();
    writer.push(&Edge {
        from: Anchor::point(from.clone()),
        to: Anchor::point(of.clone()),
        edge_type: EdgeType::Quotes,
        method: Method::SefariaSeed,
        direction: girsa_link::Direction::NotRecorded,
        source_label: "quotation".into(),
    });
    writer.flush(root).expect("the shard writes");
}

/// The one quotation on the mefaresh's paragraph, as the panel lists it.
fn quoted_from(shelf: &Shelf, at: &SegmentId) -> girsa_app::Link {
    let mefaresh = shelf.read(MEFARESH).expect("the mefaresh opens");
    let standing = mefaresh.standing(at);
    let mut links = girsa_app::touching(shelf, shelf.repairs(), &standing).links;
    assert_eq!(links.len(), 1, "one quotation was written");
    links.remove(0)
}

#[test]
fn a_quoted_seif_upstream_folded_away_is_cited_where_its_words_are_now() {
    let root = scratch("quoted-merged");
    let personal = scratch("quoted-merged-personal");
    catalogue(&root);

    let first = import(&root, vec![seif(1, "אלף"), seif(2, "בית"), seif(3, "גימל")]);
    let third = id_saying(&first, "גימל");
    let quoting = the_mefaresh(&root);
    quote(&root, &quoting, &third);

    // Nothing has moved: the row names the place the corpus named.
    let shelf = Shelf::open(&root, &personal).expect("the shelf opens");
    let before = quoted_from(&shelf, &quoting);
    assert!(before.outgoing);
    assert_eq!(before.other.from, third);
    drop(shelf);

    // Upstream folds se'if 3 into se'if 2.
    let after = import(&root, vec![seif(1, "אלף"), seif(2, "בית גימל")]);
    let merged = id_saying(&after, "בית גימל");
    assert!(
        !after.segments.iter().any(|s| s.id == third),
        "se'if 3 is not a place in this sefer any more"
    );

    let shelf = Shelf::open(&root, &personal).expect("the shelf reopens");
    let now = quoted_from(&shelf, &quoting);
    assert_eq!(
        now.other.from, merged,
        "the quotation is of the words, and the row names where they are"
    );
    assert_ne!(
        now.address, before.address,
        "the row no longer prints a se'if this sefer does not have"
    );
    assert_eq!(
        girsa_app::view::LinkRow::of(&now, girsa_app::session::Language::Hebrew, None, "other").at,
        merged.to_string(),
        "and that is the place the window is told to open"
    );
    // The row on disk was written under the old name and still is. It is what
    // names this edge in the repair layer, so following it must not rename it.
    assert_eq!(now.repaired.edge.to.from, third);

    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&personal);
}

#[test]
fn a_quoted_seif_this_importer_cut_up_is_cited_at_its_first_piece() {
    let root = scratch("quoted-cut");
    let personal = scratch("quoted-cut-personal");
    catalogue(&root);

    let sentence = "מאימתי קורין את שמע בערבית משעה שהכהנים נכנסין לאכול בתרומתן: ";
    let mut long = String::new();
    while long.chars().count() < 60_000 {
        long.push_str(sentence);
    }
    let imported = import(&root, vec![seif(1, "אלף"), seif(2, &long)]);
    let parent = imported
        .redirects
        .iter()
        .find(|row| row.why == Why::Cut)
        .expect("the cut was recorded");
    let quoting = the_mefaresh(&root);
    quote(&root, &quoting, &parent.from);

    let shelf = Shelf::open(&root, &personal).expect("the shelf opens");
    let now = quoted_from(&shelf, &quoting);
    let pieces = &parent.to;
    assert_eq!(
        Some(&now.other.from),
        pieces.iter().min(),
        "the same piece `Open::position_of` lands on when the sefer is opened there"
    );

    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&personal);
}

#[test]
fn a_quoted_seif_upstream_dropped_keeps_the_name_it_was_quoted_under() {
    // Never the nearest thing. A place upstream no longer has leads nowhere,
    // and a row that slid onto its neighbour would be a quotation nobody made.
    let root = scratch("quoted-gone");
    let personal = scratch("quoted-gone-personal");
    catalogue(&root);

    let first = import(&root, vec![seif(1, "אלף"), seif(2, "בית"), seif(3, "גימל")]);
    let third = id_saying(&first, "גימל");
    let quoting = the_mefaresh(&root);
    quote(&root, &quoting, &third);

    let after = import(&root, vec![seif(1, "אלף"), seif(2, "בית")]);
    let row = after
        .redirects
        .iter()
        .find(|row| row.from == third)
        .expect("the importer recorded that se'if 3 went");
    assert_eq!(row.why, Why::Gone);

    let shelf = Shelf::open(&root, &personal).expect("the shelf opens");
    assert_eq!(quoted_from(&shelf, &quoting).other.from, third);

    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&personal);
}

// The words inside the quoted place (#45). A quotation is of words, and a
// reader who pins it says which. These edit the source after that was said.

const QUOTED: &str = "שצריך לברך";
const SOURCE: &str = "ויש מי שאומר שצריך לברך";

/// A quotation of se'if 3 the corpus ships, pinned by the reader on the words
/// it quotes, the way the window does it: `link_pin` with the letters selected.
///
/// Filed twice, as the link build files every edge: in the shard of the work
/// it points from, and under the work it lands on, which is the only place a
/// reader standing on the source can hear of it.
fn a_pinned_quotation(root: &Path, personal: &Path) -> (SegmentId, SegmentId) {
    a_pinned_quotation_before(root, personal, &[])
}

/// The same, in a sefer that goes on after the quoted se'if.
fn a_pinned_quotation_before(
    root: &Path,
    personal: &Path,
    after: &[&str],
) -> (SegmentId, SegmentId) {
    catalogue(root);
    let mut seifim = vec![seif(1, "אלף"), seif(2, "בית"), seif(3, SOURCE)];
    seifim.extend(after.iter().enumerate().map(|(i, text)| seif(4 + i, text)));
    let first = import(root, seifim);
    let third = id_saying(&first, SOURCE);
    let quoting = the_mefaresh(root);
    quote(root, &quoting, &third);
    let edge = Edge {
        from: Anchor::point(quoting.clone()),
        to: Anchor::point(third.clone()),
        edge_type: EdgeType::Quotes,
        method: Method::SefariaSeed,
        direction: girsa_link::Direction::NotRecorded,
        source_label: "quotation".into(),
    };
    let mut landing = girsa_link::inbound::Writer::default();
    landing.push(&edge);
    landing.flush(root).expect("the landing file writes");
    girsa_link::inbound::sort_and_index(root, SEFER).expect("and is indexed");

    let (mut repairs, trouble) = girsa_link::repair::Repairs::open(personal);
    assert!(trouble.is_empty(), "{trouble:?}");
    let starts = SOURCE.chars().count() - QUOTED.chars().count();
    repairs
        .pin_named(
            &girsa_link::repair::name_of(&edge),
            &girsa_corpus::span::Anchored::new(
                third.clone(),
                starts..SOURCE.chars().count(),
                QUOTED,
            ),
            "me",
        )
        .expect("the layer takes the pin");
    (quoting, third)
}

/// The quotation as it is drawn on the source: the text of the place, and the
/// characters of it the quotation is put on.
fn drawn_on(shelf: &Shelf, at: &SegmentId) -> (String, Option<std::ops::Range<usize>>) {
    let sefer = shelf.read(SEFER).expect("the sefer opens");
    let nth = sefer.position_of(at).expect("the se'if is here");
    let segment = sefer.segments.get(nth).expect("a segment");
    let standing = sefer.standing(at);
    let touching = girsa_app::touching(shelf, shelf.repairs(), &standing);
    let span = touching
        .links
        .iter()
        .find(|link| link.work == MEFARESH)
        .and_then(|link| {
            girsa_app::links::span_on(
                link,
                &standing,
                &segment.text,
                sefer.as_printed(at),
                &segment.anchors,
                None,
                girsa_app::session::Pointing::Full,
            )
        });
    (segment.text.clone(), span)
}

fn letters(text: &str, span: &std::ops::Range<usize>) -> String {
    text.chars().skip(span.start).take(span.len()).collect()
}

/// Where the reader pinned the quotation, before anything was edited.
fn as_pinned() -> std::ops::Range<usize> {
    SOURCE.chars().count() - QUOTED.chars().count()..SOURCE.chars().count()
}

/// How the shelf prints a place of the sefer, given its name as it stands now.
fn printed(shelf: &Shelf, at: &SegmentId) -> String {
    girsa_app::sending::printed_address_in(
        shelf.work(SEFER).expect("the sefer is on the shelf"),
        Some(&shelf.sections(SEFER)),
        at,
        girsa_cite::CiteStyle::HebrewFull,
    )
}

#[test]
fn a_quotation_follows_its_words_when_upstream_adds_a_word_before_them() {
    let root = scratch("quote-edited");
    let personal = scratch("quote-edited-personal");
    let (quoting, third) = a_pinned_quotation(&root, &personal);

    let shelf = Shelf::open(&root, &personal).expect("the shelf opens");
    let (text, span) = drawn_on(&shelf, &third);
    assert_eq!(span, Some(as_pinned()));
    assert_eq!(letters(&text, &as_pinned()), QUOTED);
    drop(shelf);

    // The source is edited. The se'if keeps its name and every letter after
    // the new word is four characters further on.
    let edited = "ויש מי שאומר בזה שצריך לברך";
    let after = import(&root, vec![seif(1, "אלף"), seif(2, "בית"), seif(3, edited)]);
    assert_eq!(id_saying(&after, edited), third, "the se'if kept its name");

    let shelf = Shelf::open(&root, &personal).expect("the shelf reopens");
    let (text, span) = drawn_on(&shelf, &third);
    assert_ne!(
        letters(&text, &as_pinned()),
        QUOTED,
        "the characters that were pinned hold other letters now"
    );
    let span = span.expect("the quoted words are still in this se'if");
    assert_eq!(letters(&text, &span), QUOTED);
    assert_eq!(span.start, as_pinned().start + "בזה ".chars().count());
    assert_eq!(quoted_from(&shelf, &quoting).other.from, third);

    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&personal);
}

#[test]
fn a_quotation_follows_its_words_when_the_reader_corrects_a_word_before_them() {
    let root = scratch("quote-corrected");
    let personal = scratch("quote-corrected-personal");
    let (quoting, third) = a_pinned_quotation(&root, &personal);

    // The reader fixes the first word of the source, one letter longer.
    let mut layer = girsa_fix::Layer::open(&personal).0;
    layer
        .add(girsa_fix::Patch::new(
            third.clone(),
            0.."ויש".chars().count(),
            "ויש",
            "וייש",
            girsa_fix::Kind::Ocr,
            "me",
        ))
        .expect("the correction is written");
    drop(layer);

    let shelf = Shelf::open(&root, &personal).expect("the shelf opens");
    let (text, span) = drawn_on(&shelf, &third);
    assert_eq!(text, "וייש מי שאומר שצריך לברך", "the correction is drawn");
    assert_ne!(letters(&text, &as_pinned()), QUOTED);
    let span = span.expect("the quoted words are still in this se'if");
    assert_eq!(letters(&text, &span), QUOTED);
    assert_eq!(quoted_from(&shelf, &quoting).other.from, third);

    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&personal);
}

#[test]
fn a_quotation_follows_its_words_into_the_seif_upstream_folded_them_into() {
    let root = scratch("quote-folded");
    let personal = scratch("quote-folded-personal");
    let (quoting, third) = a_pinned_quotation(&root, &personal);

    // The words leave their se'if: another name, and other characters of it.
    let folded = format!("בית {SOURCE}");
    let after = import(&root, vec![seif(1, "אלף"), seif(2, &folded)]);
    let merged = id_saying(&after, &folded);
    assert!(!after.segments.iter().any(|s| s.id == third));

    let shelf = Shelf::open(&root, &personal).expect("the shelf opens");
    let (text, span) = drawn_on(&shelf, &merged);
    assert_ne!(letters(&text, &as_pinned()), QUOTED);
    let span = span.expect("the quoted words are in this se'if now");
    assert_eq!(letters(&text, &span), QUOTED);

    let row = quoted_from(&shelf, &quoting);
    assert_eq!(row.other.from, merged);
    assert_eq!(row.address, printed(&shelf, &merged));

    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&personal);
}

#[test]
fn a_quotation_follows_its_words_when_upstream_puts_a_seif_above_them() {
    // The commonest edit there is, and the one that leaves no row behind: the
    // quoted se'if keeps its name and its words, and is one place further down.
    let root = scratch("quote-pushed");
    let personal = scratch("quote-pushed-personal");
    let (quoting, third) = a_pinned_quotation(&root, &personal);

    let held = Shelf::open(&root, &personal).expect("the shelf opens");
    let before = quoted_from(&held, &quoting);
    assert_eq!(before.address, printed(&held, &third));

    let after = import(
        &root,
        vec![
            seif(1, "אלף"),
            seif(2, "בית"),
            seif(3, "חדש"),
            seif(4, SOURCE),
        ],
    );
    let moved = id_saying(&after, SOURCE);
    let inserted = id_saying(&after, "חדש");
    assert_eq!(
        moved.ordinal(),
        third.ordinal(),
        "the words kept their name"
    );
    assert_eq!(moved.path(), ["1", "4"], "and are the fourth se'if now");
    assert!(
        !after.redirects.iter().any(|row| row.from == third),
        "nothing was redirected, because nothing lost its name"
    );

    let shelf = Shelf::open(&root, &personal).expect("the shelf reopens");

    // From the source: the quotation is on the words, where they are.
    let (text, span) = drawn_on(&shelf, &moved);
    assert_eq!(letters(&text, &span.expect("the words are here")), QUOTED);
    assert_eq!(drawn_on(&shelf, &inserted).1, None);

    // From the sefer that quotes: the row names that place and prints it.
    let row = quoted_from(&shelf, &quoting);
    assert_eq!(
        row.other.from.to_string(),
        moved.to_string(),
        "the row is still spelled as the place the words used to be"
    );
    assert_ne!(
        row.address,
        printed(&shelf, &inserted),
        "the row prints the se'if upstream put where the quoted one was"
    );
    assert_eq!(row.address, printed(&shelf, &moved));
    assert_ne!(row.address, before.address);

    // And a shelf that was open across the import does not answer from what
    // it read before it.
    assert_eq!(
        quoted_from(&held, &quoting).other.from.to_string(),
        moved.to_string()
    );

    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&personal);
}

// The quoted text is deleted (#45). There is nowhere for the reference to
// follow it to, and the thing left to get right is what it says.

/// The row as the window is sent it.
fn sent(link: &girsa_app::Link) -> serde_json::Value {
    serde_json::to_value(girsa_app::view::LinkRow::of(
        link,
        girsa_app::session::Language::Hebrew,
        None,
        "other",
    ))
    .expect("a row serializes")
}

#[test]
fn a_quotation_of_a_seif_upstream_deleted_says_it_is_gone_and_cites_no_place() {
    let root = scratch("quote-deleted");
    let personal = scratch("quote-deleted-personal");
    let (quoting, third) = a_pinned_quotation_before(&root, &personal, &["דלת"]);

    let shelf = Shelf::open(&root, &personal).expect("the shelf opens");
    let before = sent(&quoted_from(&shelf, &quoting));
    assert_eq!(before["gone"], false);
    assert_eq!(before["address"], printed(&shelf, &third));
    drop(shelf);

    // Upstream deletes the quoted se'if outright, from the middle of the siman.
    let after = import(&root, vec![seif(1, "אלף"), seif(2, "בית"), seif(3, "דלת")]);
    let row = after
        .redirects
        .iter()
        .find(|row| row.from == third)
        .expect("the importer recorded that the quoted se'if went");
    assert_eq!(row.why, Why::Gone);
    assert!(row.to.is_empty(), "and that its words went nowhere");
    // The trap: the se'if after it has moved up into its address.
    let next = id_saying(&after, "דלת");
    assert_eq!(next.path(), third.path());

    let shelf = Shelf::open(&root, &personal).expect("the shelf reopens");
    let link = quoted_from(&shelf, &quoting);
    let row = sent(&link);
    assert_eq!(row["gone"], true, "the row says its quoted place is gone");
    assert_ne!(
        row["address"],
        printed(&shelf, &next),
        "the row cites the se'if that now stands where the deleted one stood"
    );
    assert_eq!(row["address"], "", "a place that is gone has no address");
    assert_eq!(
        row["said"], SEFER,
        "the row names the sefer and no place in it"
    );
    // It is still the same edge in the reader's layer, so it can be rejected.
    assert_eq!(link.repaired.edge.to.from, third);

    // And nothing has slid onto the neighbour: the se'if standing there now is
    // not quoted by anybody.
    assert_eq!(links_on(&shelf, &next), 0);

    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&personal);
}

/// The quotation as the panel has it standing on either end, after it has
/// been put on its words the way the shell does it.
fn placed_on(shelf: &Shelf, at: &SegmentId) -> girsa_app::Link {
    let sefer = shelf.read(at.work()).expect("the sefer opens");
    let nth = sefer.position_of(at).expect("the se'if is here");
    let segment = sefer.segments.get(nth).expect("a segment");
    let standing = sefer.standing(at);
    let mut link = girsa_app::touching(shelf, shelf.repairs(), &standing)
        .links
        .into_iter()
        .find(|link| link.work != at.work())
        .expect("the quotation is on this place");
    girsa_app::links::place(
        &mut link,
        &standing,
        &segment.text,
        sefer.as_printed(at),
        &segment.anchors,
        None,
        girsa_app::session::Pointing::Full,
    );
    link
}

#[test]
fn a_quotation_whose_words_upstream_deleted_says_they_are_not_in_the_line() {
    let root = scratch("quote-words-deleted");
    let personal = scratch("quote-words-deleted-personal");
    let (quoting, third) = a_pinned_quotation(&root, &personal);

    let shelf = Shelf::open(&root, &personal).expect("the shelf opens");
    let before = sent(&placed_on(&shelf, &third));
    assert_eq!(before["lost"], false);
    assert_eq!(before["span_from"], "pinned");
    drop(shelf);

    // Upstream deletes the quoted words and leaves the se'if.
    let left = "ויש מי שאומר";
    let after = import(&root, vec![seif(1, "אלף"), seif(2, "בית"), seif(3, left)]);
    assert_eq!(id_saying(&after, left), third, "the se'if kept its name");

    let shelf = Shelf::open(&root, &personal).expect("the shelf reopens");
    let on_the_source = placed_on(&shelf, &third);
    assert_eq!(
        on_the_source.span, None,
        "there are no such words to draw it on"
    );
    let row = sent(&on_the_source);
    assert_eq!(row["lost"], true, "and the row says so");
    assert_eq!(row["span_from"], serde_json::Value::Null);
    assert_eq!(row["gone"], false);

    // From the sefer that quotes, the place is still a place. The pin is on
    // the other end, so this row has no words of its own to have lost.
    let row = sent(&placed_on(&shelf, &quoting));
    assert_eq!(row["gone"], false);
    assert_eq!(row["lost"], false);
    assert_eq!(row["address"], printed(&shelf, &third));

    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&personal);
}
