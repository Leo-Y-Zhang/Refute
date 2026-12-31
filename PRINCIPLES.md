# Principles
Checked: 2026-12-31

## Product principles
- Refute gives a second opinion on a proof that a formula has no solution. It was written separately from
  `drat-trim`, so that one mistake cannot sit in both.
- `s VERIFIED` and exit code 0 mean one thing: a checked chain of steps ended in the empty clause.
- When the answer is unclear it says no. A binary proof gets its own answer and its own exit code, never a
  pass.
- It never solves, never trims and never writes a proof.
- In the browser the files stay in the tab.

## Design principles
- No dependencies, and no unsafe code in the checker: `Cargo.toml`, `src/lib.rs`.
- One place builds the word "verified", and it asks for a token that only the empty clause hands out:
  `src/verdict.rs`.
- For a step that needs it, the checker finds the clauses to test itself and never believes the file about
  them: `src/drat/checker.rs`, `src/checker.rs`.
- Nothing is remembered between steps but the live clauses and what follows from them alone. Every literal in
  that second part names the clause that forced it, and deleting such a clause throws all of it away, so
  deleting a clause really takes it away: `src/drat/store.rs`.
- Every size a proof can ask for has a limit: `src/limits.rs`. The formula is held in memory whole, by
  design, so its own size is the bound there.
- The page decides nothing. It shows the word the checker sent: `page/main.js`.

## Threat model
Worth protecting: the word VERIFIED. A false one would turn a wrong theorem into a published one; a false
"no" only costs time. Harm can come from a mistake in the engine, or from a file made to confuse it.
Left out on purpose: whether the formula says what its author means. Refute sees two files, not the claim,
so whoever quotes a verdict has to show where the formula came from.

| What could go wrong | What stops it | Proof |
| :-- | :-- | :-- |
| The engine accepts a step that does not follow, in a case no fixture shows | 12,000 random proofs are decided step by step by a second, naive checker and by trying every assignment | `tests/oracle.rs::random_proofs_stop_where_the_naive_checker_stops` |
| A literal is still believed after the clause that forced it was deleted | It is dropped with everything derived beside it, and worked out again from what is left | `src/drat/store.rs::the_root_trail_is_what_the_live_clauses_imply_after_any_history`: 120,000 states against a plain fixpoint |
| A database too large for 32-bit offsets reads the wrong clause | It is refused at the last address | `tests/memory.rs::b43_a_database_past_its_last_address_is_refused` |
| Refute and `drat-trim` disagree on a real solver's proof | Both judge the same proofs whenever the checker changes, and a proof that one of them did not judge is a failure | `.github/workflows/solver-gate.yml`, `tools/test_scale.sh` |
| A hint is believed although it proves nothing | Every clause length up to 8 with every number of open literals | `tests/oracle.rs::a_clause_forces_a_literal_only_when_no_other_is_open` |
| An empty, cut or unfinished proof passes | Without the empty clause there is no pass | `tests/boundary.rs::b1_empty_proof_file`, `tests/negative.rs::n6_truncated_proof`, `tests/drat.rs::d6_truncated_has_no_empty_clause` |
| A right proof is shown for the wrong formula | The steps no longer follow | `tests/negative.rs::n9_different_formula` |
| A formula file holds more clauses than its header declares, so it is one formula to `drat-trim` and another here | No verdict on it: the first clause past the number is an error | `tests/boundary.rs::b44_a_clause_past_the_declared_number_is_refused` |
| A later change prints VERIFIED without a check | One construction site, watched by a test | `tests/trust_boundary.rs::verified_has_exactly_one_construction_site` |
| A file rewrites the screen or eats the memory | Everything quoted is escaped; line, clause and variable sizes are limited | `tests/cli.rs::output_is_plain_ascii_in_every_verdict`, `tests/drat.rs::b36_the_drat_path_stops_at_its_own_variable_ceiling` |
| A script takes a missing file or `--help` for a pass | They have an exit code of their own | `tests/cli.rs::help_or_version_beside_other_arguments_never_exits_0`, `tests/cli.rs::missing_file_is_distinct_from_a_bad_proof` |
| The web page says something else than the command line, or keeps an old verdict beside a new file | Both run on the same files in CI; a changed file clears the verdict | `tools/wasm_agreement.mjs`, `tools/browser_check.mjs` |
