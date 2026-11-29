# 316 — Identity specification: the hole-closing and time sittings ledger

> AI-authored (Fable 5.2, from 2026-11-28, the human present). Notes-tier chronological ledger of
> the sittings that close the held holes of `specs/311-identity.assay.md` one at a time and then
> take up time. Nothing is ruled unless marked **[TYPED]** (the human typed it; the wording here
> is the conductor's). **[CONDUCTOR]** marks a claim that the human saw and answered; the answer
> follows it, and without a **[TYPED]** ack the claim is rationale and never a ruling. Every
> measurement is AI-run process evidence at small bounds and proves nothing. Grades: +SURE /
> ~SUSPECT / -GUESS / --WONDER. Sections are written at closures and at the human's acks, not per
> turn. Successors append sections; they do not rewrite an earlier one.

## § 1-the-cell-hole-closed

### § 1.1-the-question-and-the-lean

- The hole is `312d`'s `hole_cell_keys_under_same_parents_refer_differently`. The walk reads two
  MKeys of one cell MSort SAME when their MParents are SAME, and `DeclaresCell.isTrue` had no
  body, so no statement in force was false when such a SAME was wrong. That is the case that
  `311:0-the-problem-and-the-law` says refutes the model: a wrong answer with no false statement
  behind it.
- +SURE of the text: the prose 311 before mechanization calls a cell "a singleton MSort
  identified in its MParent" and never says who answers for that. "Declaring a cell claims
  nothing about the world" was the mechanizer's translation of the empty body. The item is a
  clarification, not the reversal of a ruling.
- **[CONDUCTOR]** three dispositions put:
  - `opt-declarer-answers-for-oneness` — the act of declaring a cell asserts that one MParent
    MReferent has one MReferent of the cell MSort; a false declaration is the cell owner's.
  - `opt-oneness-true-by-definition` — a fact that nobody speaks. It removes worlds from every
    check, makes the declarer's mistake unrepresentable, moves the blame to whoever vouched the
    probe, and admits no kill.
  - `opt-engine-stops-assuming-oneness` — the walk's cell clause goes, or waits for an explicit
    warrant. Fact transport is lost for the main carrier of facts, or every cell author types one
    more line every time.
- **[TYPED]** a gentle lean to `opt-declarer-answers-for-oneness`. Later **[TYPED]** an ack of
  the general direction and sentiment, with the cut to the specification kept minimal.

### § 1.2-rationale-kept-at-the-humans-direction

- `lean-a-strawman-shows-the-models-failure` **[TYPED]** — a strawman or world description must
  show why a shape is wrong for Dorc, and not paint a world where one user's expectation failed.
  "The user represented this wrong" answers nearly any such world under nearly any model, so the
  world alone says nothing about the model under discussion. The two real failure modes: it is
  unergonomic to describe reality correctly through an oracle, or it is impossible. Precision of
  a model is the easy task; correctness of the model is where user opinion, ergonomics, and
  trade-offs between two technically correct things enter.
- **[CONDUCTOR]** the worked case recast in those terms (a "checked-out commit" cell on a
  repository MSort that counts two worktrees as one repository): the correct description exists
  (a worktree MSort), so the failure is ergonomic. A cell costs no identity work only where the
  right MParent MSort already exists; without it the correct spelling is an MSort with a naming
  MScheme, and the wrong spelling costs nothing.
- **[TYPED]** the cell against the entity is borderline sugar, and that phrasing must not rule
  out model behaviour or requirements written on top of the distinction. The right to write
  distinct, ruled differences between a cell and another MSort is reserved; by intent the
  distinction is not purely sugar.
- **[TYPED]** intuition: this hole is exactly what differentiates a cell, in intent and not only
  in the text. A cell is a constrained thing that hangs off another thing. Its author signs up
  for the simplicity, loses power, and gains brevity and expectations shared with other users.
- **[CONDUCTOR]** put on why the distinction exists: structurally a cell is an MSort whose key
  space has one name per MParent. Its value is on the authoring side: no naming system to own,
  and a single-valued dependence on the MParent with the answer fixed. ~SUSPECT, unmeasured: the
  sentence of § 1.3 is the truth of `:guarantees-unique-referent` on a one-name shape, so the
  hole came from giving cells a species of their own. A cell buys no separation between sibling
  cells (`312cg:hold-cells-sparing-or-freshness`). The human's answer is the two lines above.
- **[TYPED]** proposed as the closure: take the lean and lift the constraint into the conceptual
  definition of a cell, "an entity that is unique within its parent", with statements about
  ownership, who modifies, and coherence.
- **[CONDUCTOR]** answered:
  - The definition says "promises" and never "is": the constraint stays a signed claim that can
    be false, or it becomes `opt-oneness-true-by-definition`.
  - A further promise joins the definition only if its falsity harms the declarer's own facts
    alone. Oneness passes. "Sibling cells are distinct things" licenses DISJOINT, and "only these
    writes change it" is an effects closure; both stay separate, explicit speech.
  - What a cell gives up is stated beside the promise: no names of its own; an identity that
    follows the MParent owner's notion of one thing, later merges included; no separation from a
    sibling cell.
- **[TYPED]** the direction and sentiment are acked. A rich or explicit redefinition of "cell"
  in these terms is set aside as more invasive than the closure needs.
- **[TYPED]** asked before ratifying: property-shaped things that a competent single author
  would reach for a cell to describe, where the oneness promise bites. **[CONDUCTOR]** found, from
  ops knowledge with nothing run, no case that cannot be described correctly, and these patterns:
  - `pat-hidden-argument-properties` — the probe takes an argument that the MParent's MKey does
    not carry (`id -nG "$u" | grep -qw "$g"` marked as one cell of the user). A wrong SAME.
  - `pat-one-word-several-things` — the tool shows one property that is several: `systemctl
    is-enabled` across scopes and `--runtime`; the three hostnames of `hostnamectl`; a live
    value against a persisted one. A wrong SAME until split, and then nothing relates the two.
  - `pat-path-property-on-an-inode` — the property belongs to the name while the path MScheme
    yields the inode (`mountpoint -q`; `dpkg -S` on a merged `/usr`; a path-derived label). A
    wrong SAME.
  - `pat-collection-valued-properties` — many addresses for one interface, one host key for each
    algorithm, several versions of one package. The honest cell is the whole set, which is
    coarse; the alternative is rows with keys, which is the naming work a cell avoids.
  - `pat-name-or-pointer-valued-properties` — a uid, a filesystem UUID, a symlink's target: naming
    or routing state that reads as a field. ~SUSPECT, not walked through invalidation.
  - Not assessed: one MState asked two questions (`cp a.conf /etc/x` against `cp b.conf /etc/x`).
- **[TYPED]** the general direction is acked after that search.

### § 1.3-the-edit

**[TYPED]** make the minimal, surgical edit that closes the hole, as the acks stand. One commit,
"(AI dsn fix) Make a cell's declarer answer for its oneness":

- `311:1.9-cell-a-singleton-sort`: `DeclaresCell.isTrue` says that two MKeys of the cell MSort
  that are within one MParent MRefer to one MReferent, or both MRefer to none. "Within one
  MParent" is the predicate that `311:1.5-token-and-the-two-warrants` already defines.
- The hole predicate and its witness are deleted. The exclusion leaves `law_same_is_sound`,
  `law_compare_same_is_sound`, their premise twins, and seven kills of the test document.
- `kill_same_is_sound_declares_cell` is new: with one cell declaration false and every other
  statement in force true, a false SAME of the walk is reachable.

Not touched: the walk's cell clause; the fact that a cell has one MKey under one MParent atom;
the composite hole. **[CONDUCTOR]**, put in chat with no reaction: `warrantsOn` of
`311:3.5-committee-law-and-attribution` does not list `DeclaresCell`, so the support of a SAME
through a cell does not name the cell's declarer.

Measured on the edited text before the commit: Windows, the hot tier (120 CPU s for each
command), the glucose solver, each command solved fresh as a targeted slice; every parse lint of
both documents empty. No lock was written.

| command | scope | result |
| --- | --- | --- |
| `law_same_is_sound`, without the exclusion | 6 but 4 Int | no counterexample; premise twin satisfiable |
| `law_compare_same_is_sound`, without the cell exclusion | 6 but 4 Int | no counterexample; premise twin satisfiable |
| `kill_same_is_sound_declares_cell` | 6 but 4 Int | satisfiable, as expected |
| `world_exists` | 6 but 4 Int | satisfiable |
| the book `two_cells_of_one_unit` | its own | the conjunction of its lines has no counterexample; its run is satisfiable |
| the kills by `:corresponds`, `:guarantees-unique-referent`, `:yields`, and a supplied MParent | 5 or 6 but 4 Int | satisfiable, as the committed lock has them |
| the kills by `:identified-in`, `:root`, and the wrapper's sentinel | 5 but 4 Int | unsatisfiable, as the committed lock has them |

Not measured: every other command of the two documents. Each now assumes one more true
statement wherever a cell declaration is in force, which can remove a counterexample or a
witness and cannot add one. The edit moved every key of both documents, so both locks owe a full
pass, after the pass that the solver change already owes.

## § 2-direction-typed-toward-time

- **[TYPED]** the only speed work in progress is the change of the default solver with a
  regenerated lock. The other tactics of `notes/313` stay tabled: they were judged theoretical,
  aggressive, or a risk to correctness against leaving them alone.
- **[TYPED]** lean, for any change to the specification: minimum churn, so probably an edit in
  place. Not decided for the time work.
- **[TYPED]** the next sittings are entirely on time.
- **[TYPED]** remark, put as a question about the token item of `312f` § 12: it seems trivially
  false that an MKey-Primary's mapping has no provenance.
