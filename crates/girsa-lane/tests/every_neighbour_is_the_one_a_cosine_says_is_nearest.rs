//! The nearest neighbours are the ones an independent cosine says are nearest.
//!
//! # Why a second opinion rather than an expected list
//!
//! `vectors.rs` was tested from the inside: persistence, signatures, restarts,
//! and the store's own answer to itself. Nothing in the tree recomputed the
//! distance, so a scoring change — a normalisation dropped, a dot product taken
//! against the wrong side, a sign flipped — would move every answer and no test
//! would notice, because the only thing asking was the thing answering.
//!
//! Here the vectors are **generated**, the distance is recomputed in this file,
//! and the two orders must be the same. That is the difference between "the
//! ranking looks reasonable" and "the ranking is the one the arithmetic gives".
//!
//! # Which distance, and why both
//!
//! `Ranked::best` documents its scores as *"Every score is an exact dot
//! product"*, and the estimate used for the shortlist is an **angle**
//! (`crate::signature`). The two agree only on vectors of length one, so the
//! population here is **unit vectors**: the dot product *is* the cosine, a
//! mis-signed or unnormalised score shows up as a wrong order, and the score
//! itself can be compared to the dot product recomputed below. A store that
//! scored by magnitude would rank these by how far the generator's last division
//! landed and fail at the first place.
//!
//! Ties are impossible by construction: the generated vectors are drawn so no two
//! have the same dot product against the query (asserted, not assumed, because a
//! tie would make the comparison meaningless rather than wrong).
#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::path::PathBuf;

use girsa_corpus::segment::{Ordinal, SegmentId};
use girsa_lane::vectors::Vectors;

/// A seeded generator: the same numbers on every machine, so a failure is
/// reproducible by rerunning the file.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// Between -1 and 1, to three places — coarse on purpose, so a difference of
    /// one float in the last place cannot be what a failure reports.
    fn unit(&mut self) -> f32 {
        #[allow(clippy::cast_precision_loss)]
        let raw = (self.next() % 2001) as f32 / 1000.0;
        raw - 1.0
    }

    /// A **unit** vector: the dot product is then the cosine, and the store's
    /// documented score is comparable with a number this file computes.
    fn vector(&mut self, dims: usize) -> Vec<f32> {
        let raw: Vec<f32> = (0..dims).map(|_| self.unit()).collect();
        let norm = raw.iter().map(|one| one * one).sum::<f32>().sqrt();
        raw.iter().map(|one| one / norm).collect()
    }
}

const DIMS: usize = 32;

fn dot(a: &[f32], b: &[f32]) -> f32 {
    let mut sum = 0.0f32;
    for at in 0..a.len() {
        sum += a[at] * b[at];
    }
    sum
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(name);
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

fn id(n: u32) -> SegmentId {
    SegmentId::new(
        "bavli/berakhot".to_string(),
        vec!["2a".to_string(), n.to_string()],
        Ordinal::root(n),
    )
}

/// A store of generated vectors, and the vectors themselves.
fn store(name: &str, count: u32) -> (Vectors, Vec<(SegmentId, Vec<f32>)>, PathBuf) {
    let root = scratch(name);
    std::fs::create_dir_all(&root).expect("a personal directory");
    let (mut vectors, trouble) = Vectors::open(&root, "bavli/berakhot", "test-model@32", DIMS);
    assert!(
        trouble.is_empty(),
        "the store opened with trouble: {trouble:?}"
    );
    let mut rng = Rng(0xC0FF_EE00_1234_5678);
    let mut written = Vec::new();
    for at in 1..=count {
        let vector = rng.vector(DIMS);
        let segment = id(at);
        vectors.record(&segment, &vector).expect("a vector");
        written.push((segment, vector));
    }
    (vectors, written, root)
}

#[test]
fn the_neighbours_are_the_ones_a_cosine_puts_first() {
    let (vectors, written, root) = store("girsa-lane-cosine", 40);
    let mut rng = Rng(0x1111_2222_3333_4444);

    // Ten queries, not one: a single query can agree by luck.
    for query_at in 1..=10 {
        let query = rng.vector(DIMS);
        let mut mine: Vec<(SegmentId, f32)> = written
            .iter()
            .map(|(segment, vector)| (segment.clone(), dot(&query, vector)))
            .collect();
        mine.sort_by(|a, b| b.1.partial_cmp(&a.1).expect("a score"));

        // The generated vectors are drawn so no two cosines are equal; if that
        // ever stops being true the comparison below stops meaning anything.
        let ties = mine
            .windows(2)
            .filter(|pair| (pair[0].1 - pair[1].1).abs() < 1e-6)
            .count();
        assert_eq!(
            ties, 0,
            "query {query_at}: two vectors tie, so the order is not one order"
        );

        let asked = vectors.nearest(&query, 5).expect("an answer");
        assert_eq!(asked.len(), 5, "query {query_at}: five were asked for");
        for (at, (segment, score)) in asked.iter().enumerate() {
            assert_eq!(
                segment, &mine[at].0,
                "query {query_at}: place {at} is {} by the store and {} by the dot product",
                segment, mine[at].0
            );
            assert!(
                (score - mine[at].1).abs() < 1e-5,
                "query {query_at}: place {at} scores {score} in the store and {} by the dot product",
                mine[at].1
            );
        }
    }
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_vector_is_nearest_itself() {
    // The degenerate case every distance has a rule for, checked on the real
    // store rather than on the formula in this file: a stored vector asked about
    // comes back first, with a score of one.
    let (vectors, written, root) = store("girsa-lane-self", 12);
    for (segment, vector) in &written {
        let asked = vectors.nearest(vector, 1).expect("an answer");
        assert_eq!(asked.len(), 1);
        assert_eq!(&asked[0].0, segment, "{} is not its own nearest", segment);
        // A unit vector against itself is one, and that is the number the store
        // must print — not the vector's magnitude, not a re-normalised guess.
        assert!(
            (asked[0].1 - 1.0).abs() < 1e-4,
            "{} scores {} against itself",
            segment,
            asked[0].1
        );
    }
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_vector_that_was_never_stored_is_not_in_the_answer() {
    // The other half of a ranking: what is *not* in it. A store that answered
    // with everything stored would pass both tests above by never filtering.
    let (vectors, written, root) = store("girsa-lane-absent", 8);
    let query = vec![0.25f32; DIMS];
    let asked = vectors
        .nearest(&query, written.len() + 5)
        .expect("an answer");
    assert_eq!(
        asked.len(),
        written.len(),
        "a store of {} answered with {}",
        written.len(),
        asked.len()
    );
    let known: std::collections::BTreeSet<String> = written
        .iter()
        .map(|(segment, _)| segment.to_string())
        .collect();
    for (segment, _) in &asked {
        assert!(
            known.contains(&segment.to_string()),
            "{segment} was never stored and came back anyway"
        );
    }
    let _ = std::fs::remove_dir_all(&root);
}
