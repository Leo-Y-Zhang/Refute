//! Random proofs, judged by a second checker that is too simple to be clever.
//!
//! The fixtures pin the mistakes somebody thought of. This file is for the
//! others. It writes small random formulas and proofs, decides every step with
//! a checker that rescans every clause until nothing changes, and requires
//! Refute to stop at the same line in both formats. Below that sits a truth
//! neither checker has a say in: a formula with a model has no refutation, and
//! the model is found by trying every assignment.
//!
//! It needs no solver and no `drat-trim`, so it runs on every push. The run is
//! deterministic, and a failure prints the formula and the proof.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    clippy::panic
)]

use std::fmt::Write as _;
use std::io::Cursor;

use refute::{check_readers_with_format, Format, Limits, Verdict};

const CASES: usize = 12_000;

/// Every step passed and the empty clause never came.
const END: u64 = u64::MAX;

struct Random(u64);

impl Random {
    /// A number below `n`, from xorshift64*.
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        let word = self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 33;
        usize::try_from(word).unwrap() % n
    }

    /// One to `longest` literals. One may repeat, or meet its own negation.
    fn clause(&mut self, vars: usize, longest: usize) -> Vec<i32> {
        (0..=self.below(longest))
            .map(|_| {
                let var = i32::try_from(self.below(vars) + 1).unwrap();
                if self.below(2) == 0 {
                    var
                } else {
                    -var
                }
            })
            .collect()
    }
}

/// The live clauses, each with its LRAT identifier.
type Live = Vec<(usize, Vec<i32>)>;

/// Adds every forced literal to `truth`, rescanning everything until nothing
/// changes. Returns the clauses that did it and whether the last one failed.
fn propagate(live: &Live, truth: &mut Vec<i32>) -> (String, bool) {
    let mut used = String::new();
    let mut changed = true;
    while changed {
        changed = false;
        for (id, clause) in live {
            if clause.iter().any(|lit| truth.contains(lit)) {
                continue;
            }
            let mut open = clause.clone();
            open.retain(|lit| !truth.contains(&-lit));
            open.dedup_by_key(|lit| *lit);
            if open.iter().any(|lit| *lit != open[0]) {
                continue;
            }
            write!(used, "{id} ").unwrap();
            match open.first() {
                None => return (used, true),
                Some(lit) => truth.push(*lit),
            }
            changed = true;
        }
    }
    (used, false)
}

/// Hints for a step that does not follow, each wrong in one place only: a
/// clause with several open literals is used as if it had one.
fn cheats(live: &Live, lemma: &[i32]) -> Vec<String> {
    let mut truth: Vec<i32> = lemma.iter().map(|lit| -lit).collect();
    let (forced, _) = propagate(live, &mut truth);
    let mut found = Vec::new();
    for (id, clause) in live {
        let open = clause.iter().filter(|lit| !truth.contains(&-**lit));
        let Some(first) = open.min() else { continue };
        if clause.iter().any(|lit| truth.contains(lit)) {
            continue;
        }
        let mut under = truth.clone();
        under.push(*first);
        let (used, conflict) = propagate(live, &mut under);
        if conflict {
            found.push(format!("{forced}{id} {used}"));
        }
    }
    found
}

/// The LRAT hints that prove `lemma`, or nothing when it does not follow.
fn justify(live: &Live, lemma: &[i32]) -> Option<String> {
    let mut truth: Vec<i32> = Vec::new();
    for lit in lemma {
        if truth.contains(lit) {
            return Some(String::new());
        }
        truth.push(-lit);
    }
    let (mut hints, conflict) = propagate(live, &mut truth);
    if conflict {
        return Some(hints);
    }
    let pivot = *lemma.first()?;
    let mut candidates = 0;
    for (id, clause) in live.iter().filter(|(_, clause)| clause.contains(&-pivot)) {
        candidates += 1;
        write!(hints, "-{id} ").unwrap();
        let mut others = clause.clone();
        others.retain(|lit| *lit != -pivot);
        if others
            .iter()
            .any(|lit| truth.contains(lit) || others.contains(&-lit))
        {
            continue;
        }
        let mut under = truth.clone();
        under.extend(others.iter().map(|lit| -lit));
        let (used, conflict) = propagate(live, &mut under);
        if !conflict {
            return None;
        }
        hints += &used;
    }
    // With no candidate at all, LRAT writes no hints.
    Some(if candidates == 0 {
        String::new()
    } else {
        hints
    })
}

fn has_a_model(vars: usize, clauses: &[Vec<i32>]) -> bool {
    (0_u32..1 << vars).any(|bits| {
        clauses.iter().all(|clause| {
            clause
                .iter()
                .any(|lit| (bits >> (lit.unsigned_abs() - 1) & 1 == 1) == (*lit > 0))
        })
    })
}

/// The literals and their closing zero.
fn text(lits: &[i32]) -> String {
    let mut out = String::new();
    for lit in lits {
        write!(out, "{lit} ").unwrap();
    }
    out + "0"
}

/// 0 for a verified proof, otherwise the line Refute stopped at, or `END`.
fn refute(cnf: &str, proof: &str, format: Format, dead_arena: usize) -> u64 {
    let limits = Limits {
        max_dead_arena_lits: dead_arena,
        ..Limits::default()
    };
    let outcome = check_readers_with_format(Cursor::new(cnf), Cursor::new(proof), &limits, format);
    match outcome.verdict {
        Verdict::Verified => 0,
        Verdict::NotVerified(rejection) if rejection.line == 0 => END,
        Verdict::NotVerified(rejection) => rejection.line,
        Verdict::Unsupported(_) => panic!("a text proof was called binary"),
    }
}

/// Requires every one of these hint lists to be refused for a step that does
/// not follow, at the line it stands on.
fn refuse(cnf: &str, before: &str, step: &str, lists: &[String], line: u64) {
    for list in lists {
        let proof = format!("{before}{step} {list}0\n");
        let found = refute(cnf, &proof, Format::Lrat, 0);
        assert_eq!(found, line, "a false step\n{cnf}proof\n{proof}");
    }
}

#[test]
fn random_proofs_stop_where_the_naive_checker_stops() {
    let mut random = Random(0x5EED_0F00_D5EE_D001);
    let (mut verified, mut rejected, mut rat, mut cheated, mut changed) = (0, 0, 0, 0, 0);
    for _ in 0..CASES {
        let vars = 2 + random.below(7);
        let longest = 1 + random.below(vars);
        let formula: Vec<Vec<i32>> = (0..2 + random.below(5 * vars))
            .map(|_| random.clause(vars, longest))
            .collect();
        let mut cnf = format!("p cnf {vars} {}\n", formula.len());
        for clause in &formula {
            writeln!(cnf, "{}", text(clause)).unwrap();
        }

        let mut live: Live = (1..).zip(formula.iter().cloned()).collect();
        let mut next_id = formula.len() + 1;
        let (mut drat, mut lrat) = (String::new(), String::new());
        let mut expected = END;
        for line in 1..=25 {
            if random.below(4) == 0 && !live.is_empty() {
                let (id, mut clause) = live.remove(random.below(live.len()));
                clause.reverse();
                writeln!(drat, "d {}", text(&clause)).unwrap();
                writeln!(lrat, "{next_id} d {id} 0").unwrap();
                continue;
            }
            // The empty clause as soon as it follows. Until then steps that
            // hold, where one can be found, so that proofs get long, and now and
            // then whatever comes first.
            let tries = if random.below(6) == 0 { 1 } else { 12 };
            let mut lemma = Vec::new();
            let mut hints = justify(&live, &lemma);
            if hints.is_none() {
                let lists = cheats(&live, &lemma);
                refuse(&cnf, &lrat, &format!("{next_id} 0"), &lists, line);
                cheated += lists.len();
            }
            for _ in 0..tries {
                if hints.is_none() {
                    lemma = random.clause(vars, longest);
                    hints = justify(&live, &lemma);
                }
            }
            writeln!(drat, "{}", text(&lemma)).unwrap();
            let Some(hints) = hints else {
                // It does not follow, so no list of hints can make it.
                let mut lists = cheats(&live, &lemma);
                for _ in 0..12 {
                    let mut list = String::new();
                    for _ in 0..random.below(7) {
                        let sign = if random.below(5) == 0 { "-" } else { "" };
                        write!(list, "{sign}{} ", 1 + random.below(next_id)).unwrap();
                    }
                    lists.push(list);
                }
                refuse(
                    &cnf,
                    &lrat,
                    &format!("{next_id} {}", text(&lemma)),
                    &lists,
                    line,
                );
                writeln!(lrat, "{next_id} {} 1 0", text(&lemma)).unwrap();
                expected = line;
                break;
            };
            writeln!(lrat, "{next_id} {} {hints}0", text(&lemma)).unwrap();
            rat += u32::from(hints.contains('-'));
            if lemma.is_empty() {
                expected = 0;
                break;
            }
            live.push((next_id, lemma));
            next_id += 1;
        }

        let case = format!("formula\n{cnf}proof\n{drat}as LRAT\n{lrat}");
        for dead_arena in [0, Limits::default().max_dead_arena_lits] {
            let found = refute(&cnf, &drat, Format::Drat, dead_arena);
            assert_eq!(found, expected, "DRAT, arena floor {dead_arena}\n{case}");
        }
        let found = refute(&cnf, &lrat, Format::Lrat, 0);
        assert_eq!(found, expected, "LRAT\n{case}");
        let satisfiable = has_a_model(vars, &formula);
        assert!(
            expected != 0 || !satisfiable,
            "refuted, with a model\n{case}"
        );
        verified += u32::from(expected == 0);
        rejected += u32::from(expected != 0 && expected != END);

        // Now one number changed. The proof may still hold, so all that is
        // asked is that a formula with a model is never refuted.
        if !satisfiable || lrat.is_empty() {
            continue;
        }
        let claim = format!(
            "{} 0 {} {} 0\n",
            next_id + 1,
            1 + random.below(next_id),
            1 + random.below(next_id)
        );
        for (proof, last, format) in [
            (&drat, "0\n", Format::Drat),
            (&lrat, claim.as_str(), Format::Lrat),
        ] {
            let mut tokens: Vec<&str> = proof.split_inclusive([' ', '\n']).collect();
            let at = random.below(tokens.len());
            let sign = if random.below(2) == 0 { "" } else { "-" };
            let end = if tokens[at].ends_with('\n') {
                "\n"
            } else {
                " "
            };
            let number = format!("{sign}{}{end}", random.below(next_id + 1));
            tokens[at] = &number;
            let forged = tokens.concat() + last;
            let found = refute(&cnf, &forged, format, 0);
            assert_ne!(found, 0, "refuted, with a model\n{cnf}proof\n{forged}");
            changed += 1;
        }
    }
    println!("{verified} verified, {rejected} rejected, {rat} RAT steps, {cheated} cheats, {changed} changed");
    let least = [verified, rejected, rat, changed].into_iter().min();
    assert!(
        least > Some(1000) && cheated > 1000,
        "too few cases of one kind"
    );
}

/// Every clause of two to eight literals, with every number of them left open.
/// Only with one open literal does the clause force it. With two or more the
/// formula has a model, whichever of them the hints pretend is forced.
#[test]
fn a_clause_forces_a_literal_only_when_no_other_is_open() {
    for len in 2..=8 {
        for open in 1..=len {
            for forced in 1..=open {
                let long: Vec<i32> = (1..=len).collect();
                let mut clauses: Vec<Vec<i32>> = (open + 1..=len).map(|v| vec![-v]).collect();
                clauses.push(long);
                clauses.push(vec![-forced]);
                let mut cnf = format!("p cnf {len} {}\n", clauses.len());
                let mut hints = String::new();
                for (id, clause) in (1..).zip(&clauses) {
                    writeln!(cnf, "{}", text(clause)).unwrap();
                    write!(hints, "{id} ").unwrap();
                }
                let vars = usize::try_from(len).unwrap();
                assert_eq!(has_a_model(vars, &clauses), open > 1);
                let line = u64::from(open > 1);
                let step = format!("{} 0 {hints}0\n", clauses.len() + 1);
                assert_eq!(refute(&cnf, &step, Format::Lrat, 0), line, "{cnf}{step}");
                assert_eq!(refute(&cnf, "0\n", Format::Drat, 0), line, "{cnf}");
            }
        }
    }
}
