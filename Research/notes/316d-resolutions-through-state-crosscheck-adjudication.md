# 316d — Resolutions through state: the crosscheck, adjudicated

> AI-authored (Fable 5.2 conductor, 2026-12-02, the human away). Notes-tier. The adjudication of
> four clean-context reviews of the change on `ai/r31-identity-resolution-as-state` to
> `specs/311-identity.assay.md` (cited as `311`) and `specs/311w-identity.tests.assay.md` (cited
> as `311w`), read against `ai/main`. The reports are kept as delivered: `notes/316da` (Fable,
> neutral), `notes/316db` (Fable, adversarial), `notes/316dc` (GPT-6-Astra, neutral), `notes/316dd`
> (GPT-6-Astra, adversarial). The two Fable lanes are this conductor's lineage and add no
> independence of lineage; the two Astra lanes could not start the solver in their sandbox and
> worked by reading. Everything here is **[CONDUCTOR]** and acked by nobody; nothing is ruled.
> Grades: +SURE / ~SUSPECT / -GUESS / --WONDER. "Checked" means that this conductor ran a probe
> of its own or read the fence; a finding not so marked is a lane's word.

## § 1-the-remit-and-how-it-ran

- **[TYPED]** the panel: "2x Fable, 2x Astra"; "I want to *specifically* be certain of the
  (experimental?) shift to bindings-as-state merging. Leave them latitude to attack that in both
  directions"; "I want their findings both on correctness *and* value-loss, both for and against
  the shift."
- Each pair was one neutral brief and one brief that disowned the change and owned the doubt, in
  both directions. No brief named a suspected weak point. The Fable lanes ran one after the
  other, each told to read first, then reason with no tool, then solve; the adversarial one was
  told not to read the others' reports.
- A first dispatch of each Astra lane stopped at once: its brief told it to stop without
  file-read tools, and it reads files through its shell. The sentence was corrected and each
  lane was run again in a fresh worktree.

## § 2-where-the-four-agree

- `agr-no-law-of-the-build-was-broken` — no lane found a counterexample to a law of the build
  under that law's premises. Both Fable lanes tried with the solver at five atoms or fewer.
- `agr-the-re-encoding-moved-no-meaning` — all four read the tabulations of `316a` § 15.2
  against the bodies they replaced and found no change; both Fable lanes also checked it, at
  four atoms.
- `agr-the-old-rules-were-wrong-at-a-root` — the three rules of `ai/main` never made stale an
  MKey scoped in an MWorld. `316da` and `316db` each hold a world, with every statement true, in
  which the old rules keep a root-level MKey that has moved, and `316da`'s world has the old
  test spare a fact that reads it. So "roots lose their free pass" (`316b` § 2.1) removes a
  wrong answer and no value.
- `agr-persistence-stands-on-one-premise-that-nobody-signs` — the truth of a MResolution bounds
  what its answer depended on from above only. That the marks cover what the name in fact rests
  on is said nowhere but in the third premise of `311:3.6`. All four say so; § 3 holds what the
  two Fable lanes built on it.
- `agr-a-site-that-writes-nothing-need-not-invalidate` — as built, an MSite with a closed and
  empty at-most set invalidates every MKey with an unvouched level. All four call that loss
  unforced. `316da` and `316db` each asked the persistence law with invalidation limited to an
  MSite whose writeset is ⊤ or has a member, under one premise more, that no MKey moves at an
  MExecution that writes nothing: no counterexample at four atoms, and in `316da` at five atoms
  and nine statements. Without the added premise it has a counterexample.
- `agr-the-evidence-is-thinner-than-the-count-of-greens` — the locks beside the documents are
  those of `ai/main` and describe another text; the persistence law at thirteen statements has
  no result; `316a` § 15.3's starved law is a warning for every other command.
- `agr-the-writer-through-a-moved-name-is-still-open` — `311:3.3.2` and the one hole of
  `311:3.6`, as before the change.

## § 3-the-finding-that-matters-most

`fnd-a-vouch-can-leave-out-what-the-engine-itself-knows` (+SURE of the worlds, checked;
~SUSPECT of what a sitting should make of them). Correctness; against the build as it stands,
and the design before it has this case right.

- From `316db` § 3.1 to § 3.3, with `316da`'s
  `fnd-the-catalog-of-a-looked-up-name-is-no-level` reaching the same place alone. A natural
  MKey is scoped in an MKey, its MParent-Catalog. An MSite's one closed entry is that catalog,
  and its MExecution writes the catalog's MReferent. The MResolution of the name marks something
  else. The name is not stale after the write.
- Checked by this conductor with a probe of its own, at five atoms and thirteen statements, in
  worlds with no wrapper, no composite MKey, no MCorrespondence, no cell, no entry given whole,
  and every chain ended at a MRoot's MWorld. Under the six premises of the persistence law and
  outside its holes, such a world exists with the catalog as the MVantage's ambient instance.
  With the movement premise dropped, and every statement in force true at each instant with the
  engine's axioms: such a world exists in which the name then moves.
- So in the mechanized model that world is a wrong answer with no false statement, which
  `311:0` calls a refutation. In the reading the design intends, the vouch is false there, since
  the name does rest on the catalog; the fences cannot say so, because a vouch with nothing in
  "depended on" is true under any marks.
- Why `ai/main` had it right. With no closing act, the MParent-Catalog was a MTraversal member
  given whole, and a write to it invalidated. A closing act that left the catalog out was false
  by its own truth sentence, since the engine's axiom puts the catalog on the route. The rebuild
  kept that statement for containment and stopped reading it for invalidation.
- The same shape one level up (`316db` § 3.2): a store is written, each MResolution on a
  member's chain marks a bystander, and the member is not stale. Sparing keeps its floor there,
  since `compare()` answers UNKNOWN for the fact's own read against its container; the
  staleness answer and the persistence law do not.
- `316db` § 3.1 also holds a world, outside every hole, in which a fact is spared past a write to
  a catalog that a seat supplied, while the fact's name moves. Not checked here.
- What a sitting has to choose between, as the lanes put it and with none recommended here: the
  lower bound goes into the vouch's own truth; or a world fact ties what a MResolution depended
  on to the catalog and chain that the engine already holds; or the engine keeps a structural
  floor (the catalog and the chain are levels) beside the vouch; or a normative sentence names
  the residue. `316b` § 2.3 has the human's typed floor for this: any weaker treatment of a name
  than the default treatment of state "must have a reason".

## § 4-other-findings-on-correctness

- `fnd-the-new-laws-restate-the-sparing-law` (`316db` § 3.4; +SURE, checked by reading) — both
  commands of `law_a_surviving_resolution_is_unaffected` have the body of the sparing law at a
  scope inside it. They add twins and no claim. `316db` also asked the survival law with the
  chain through reads and the vouched levels removed from survival: no counterexample at five
  atoms and nine statements. So those two parts of the change are tested by the persistence law
  and by books only.
- `fnd-the-eleven-statement-row-cannot-seat-stage-five` (`316db` § 3.5; +SURE of the arithmetic,
  checked by reading) — at five atoms a world in which anything survives a write has a MRoute, a
  MRoot's MWorld, and at most three MKeys. A member of a store kept past a write to a sibling
  needs twelve statements. So the command that `316a` § 15.5 added says nothing of that shape.
  `316db` asked two smaller claims in plain worlds, at thirteen to sixteen statements with one
  or two MExecutions: no counterexample.
- `fnd-six-books-no-longer-discriminate` (`316db` § 3.6; `316dc`) — in the six books where nobody
  vouches a MResolution, every MSite invalidates every MKey by the first case, whatever it
  writes. The books that can go red on the logic of invalidation are `311w:2.6.5`, `3.3.3`,
  `3.6.3`, and the two pins of `2.6.6` and `2.6.7`. The loop book is owed a vouched twin.
- `fnd-normative-sentences-the-fences-no-longer-carry` (`316db` § 3.7, `316dd`, `316dc`; +SURE,
  checked by reading for the first three) — `311:3.3.1` and `311:1.1.1` still say that a
  lifecycle write to what a thing is scoped in gives it a new MReferent, and invalidation now
  reads no chain; `311:1.6`'s translation still names a hole that left; `311:1.7.1` says that a
  MResolution's target is not its backing, and `311w:2.6.5` vouches exactly that;
  `311:3.5.1` says each invalidated conclusion names a writeset, and the first case names none;
  the support functions of `311:3.5` and the index of `311:5.2` name no MResolution; `311:2.5`'s
  sentence for the vouch and its fence differ where nothing is marked (older than the change).
- `fnd-more-true-speech-can-remove-a-sparing` (`316dc`; +SURE by reading) — every MResolution in
  force for a level must survive, so a second true and more cautious one withdraws what the
  first allowed. `316b` § 9.2 holds that as a builder's reading. It sits against the
  monotonicity that `USER_STORY.md` promises of an installed oracle.
- `fnd-every-survival-ends-in-a-ring` (`316dc`, `316dd`; +SURE by reading) — empty marks read as
  ⊤ and each marked read needs a MResolution, so each surviving fact reaches a ring, a
  self-mark at the least. A rule against rings would remove every survival; what rings across
  two speakers owe (`316b` § 7.3) is therefore a question about ordinary survival.
- `fnd-a-facts-topic-need-not-be-among-its-reads` (`316db` § 3.12; older than the change) — a
  world spares a fact past the MSite at which its own topic moves, where the topic is no marked
  read.

## § 5-findings-on-value

- `fnd-stage-five-is-reachable-by-speech-and-the-honest-speech-is-missing` (`316da` § 4, `316db`
  § 3.8; each with worlds) — under the old rules no statement could spare a fact past a write to
  a sibling in one store. Under the build a world does, where the store's MResolution marks a
  member or a bystander. Where each store marks itself, which is how the books vouch a leaf,
  nothing beneath it survives a write beneath it, up to the root. `316db` pinned `311w:2.6.3`
  three ways and got each answer. So the change moves stage five from "no speech reaches it" to
  "reached by a vouch that has no honest spelling yet"; the holds
  `312cg:hold-catalog-entries-as-referents` and `312cg:hold-stdlib-key-space-over-the-boots-children`
  are that spelling.
- `fnd-the-default-costs-more-and-names-who-can-repair-it` (`316da`) — each refusal now has an
  object behind it, a level nobody vouched or a MResolution one MSite disturbed, which the aid
  plane can show; the token rule had none. The burden lands on MScheme owners and most of all
  on the standard library.
- `fnd-one-lookup-is-described-twice` (`316da`, `316db` § 3.11) — the emitted MTraversal and the
  marked reads usually name the same MKeys under two truth sentences, and § 3 is a world where
  they differ. `316b` § 8.4 already holds this as the human's to dig into.
- `fnd-without-the-flag-identity-is-withdrawn-too` (`316da`, `316db`) — no elision is lost by
  the letter, since nothing was spared without the flag before. `compareAt` now answers UNKNOWN
  after any MSite with the flag off, and `311:3.2.1` still says otherwise.

## § 6-what-this-conductor-did-on-the-reports

- `316db` § 3.10 is right about a book of this arc: `311w:2.6.6` pinned that an MSite which writes
  nothing invalidates an unvouched id, and cited an ack that speaks of an unmodeled command.
  The two assertions and their sentences are removed, "(AI dsn fix) Unpin what a site that
  writes nothing does to an unvouched id; nobody ruled it"; the book still dies with the first
  case of invalidation removed.
- Nothing else was changed for the reports. Each item of § 3 to § 5 is a design act or a retune
  of normative prose, and none is this arc's to make.

## § 7-how-to-read-this

- The neutral and adversarial lanes agree on § 2 and § 3, which is the strongest signal here.
  It is still two lanes of one lineage with worlds and two of another without.
- Raised by one lane only, and so to be checked before it is leaned on: the sparing past a
  supplied catalog of § 3; `fnd-a-facts-topic-need-not-be-among-its-reads`;
  `fnd-more-true-speech-can-remove-a-sparing`.
- No lane argued for a return to the three rules, and each that weighed it argued against.
