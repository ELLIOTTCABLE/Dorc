# 316 — Identity specification: a sittings ledger

> AI-authored (Fable 5.2, from 2026-11-28, the human present). Notes-tier ledger of design
> sittings over `specs/311-identity.assay.md`. **[TYPED]** is the human's own words, verbatim, in
> double quotes. **[HUMAN]** is the human's position in the conductor's wording. **[CONDUCTOR]**
> is the conductor's and is not acked unless a human line beside it says so. Measurements are
> AI-run process evidence at small bounds. Grades: +SURE / ~SUSPECT / -GUESS / --WONDER.
> Successors append sections; they do not rewrite an earlier one.

## § 1-the-cell-hole-closed

The hole was `312d`'s `hole_cell_keys_under_same_parents_refer_differently`: the walk reads two
MKeys of one cell MSort SAME when their MParents are SAME, while `DeclaresCell.isTrue` had no
body, so a wrong SAME there had no false statement behind it.

### § 1.1-the-ruling

- Three dispositions were put: the cell's declarer answers for it by the act of declaring; it
  is true by definition, a fact that nobody speaks; the engine stops assuming it.
- **[TYPED]** "Out of these, my gentle lean is also "option 1."" (the declarer answers).
- **[TYPED]** "I ack general direction and sentiment, but want to walk back and minimize the
  actual cut to the spec."
- **[HUMAN]** a rich or explicit redefinition of "cell" in terms of this constraint is set aside
  for now, as more invasive than the closure needs.

### § 1.2-rationale

- `lean-a-strawman-shows-the-models-failure` **[HUMAN]** — a strawman must show why a shape is
  wrong for Dorc: either it is unergonomic to describe reality correctly through an oracle, or
  it is impossible. A world where one user modelled something wrongly can be answered with "the
  user represented this wrong" under any model, so it says nothing about the model.
- **[TYPED]** on the cell against other MSorts being borderline sugar: "it's not *purely* sugar,
  at least by intent, at least not yet." The right to rule concrete differences between a cell
  and another MSort is reserved.
- **[HUMAN]** intuition: this constraint is exactly what differentiates a cell. A cell is a
  constrained thing hung off another thing; its author signs up for simplicity, loses power, and
  gains brevity and expectations shared with other users.
- **[CONDUCTOR]** strong leans, unacked beyond the general ack of § 1.1:
  - any future definition says the declarer "promises" oneness, never that a cell "is" one for
    each MParent, or the constraint becomes a fact that cannot be false or attributed;
  - a further promise joins a cell's definition only if its falsity harms the declarer's own
    facts alone. Oneness passes; "sibling cells are distinct" and "only these writes change it"
    do not.
- **[CONDUCTOR]** at the human's request, a search for property-shaped things where the promise
  bites a competent single author; from ops knowledge, nothing run. None is impossible to
  describe correctly. The patterns: `pat-hidden-argument-properties` (the probe takes an argument
  the MParent's MKey lacks), `pat-one-word-several-things` (scopes; live against persisted),
  `pat-path-property-on-an-inode`, `pat-collection-valued-properties`, and
  `pat-name-or-pointer-valued-properties`. The first three give a wrong SAME.

### § 1.3-the-edit

**[TYPED]** "Make the minimal, surgical, focused edit that closes this hole, according to your
understanding of my acks." Commit "(AI dsn fix) Make a cell's declarer answer for its oneness":

- `DeclaresCell.isTrue` (`311:1.9-cell-a-singleton-sort`) now says that two MKeys of the cell
  MSort that are within one MParent MRefer to one MReferent, or both MRefer to none.
- The hole predicate and its witness are deleted; its exclusion leaves the two SAME laws, their
  premise twins, and seven kills; `kill_same_is_sound_declares_cell` is new.
- Measured before the commit (Windows, hot tier, glucose, 6 but 4 Int, each solved fresh): both
  SAME laws have no counterexample and satisfiable twins; the new kill is satisfiable; the seven
  edited kills and the book `two_cells_of_one_unit` agree with the committed lock. No other
  command was run and no lock was written; both locks owe a full pass.
- **[CONDUCTOR]**, unacked: `warrantsOn` (`311:3.5-committee-law-and-attribution`) does not list
  `DeclaresCell`, so the support of a SAME through a cell does not name the cell's declarer.

## § 2-other-lines-of-the-sitting

- **[TYPED]** on speed work: "we're *exclusively* pursuing swapping out the default solver and
  regenerating the lock, for now." The other tactics of `notes/313` stay tabled.
- **[TYPED]** on how any later change lands: "I would lean minimum-churn, so probably
  edit-in-place, yes; but we're not there yet."
- **[TYPED]** on how time is encoded, a possibility and not a ruling: "it's possible that the
  suggested 'step-indexed' ltime encoding is appropriate for the current problem,
  entirely-besides the earlier reasoning, to *reserve* `var` time for wallclock, against the
  specification encoding future wallclock concepts that are tabled." The standing direction on
  the encoding is split: `30Y` § 4 and the `using-alloy` skill name Alloy 6's `var`;
  `312d:str-static-over-lines-not-temporal` and `314a:rul-host-state-changes-only-at-book-actions`
  name structure.
- **[HUMAN]** the analysis, planning, and execution of the time work go to a later conductor;
  this sitting only scouted the prior work for it.
- **[TYPED]** on the token item of `312f` § 12: "It seems trivially false that a primary-key's
  mapping "doesn't have provenance.""
