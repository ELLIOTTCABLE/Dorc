# 316db — Resolutions through state: an adversarial crosscheck (Fable, a)

> AI-authored (Fable 5.2, 2026-12-02), a clean-context adversarial review. Notes-tier. The subject
> is the change on `ai/r31-identity-resolution-as-state` to `specs/311-identity.assay.md` (cited as
> `311`) and `specs/311w-identity.tests.assay.md` (cited as `311w`), read against `ai/main`.
> Nothing under `specs/` was edited and nothing was committed. The brief asked where the change
> fails, on correctness and on value, and asked for the opposite wherever the evidence went that
> way. `316b-what-a-reference-rests-on-ledger` and `316a-alloy-checking-speed-ledger` § 15 were
> read as the author's claims. No other review of this change was read. Grades: +SURE / ~SUSPECT /
> -GUESS / --WONDER. Every solver result is AI-run process evidence, one run on one workstation, at
> the scope written beside it; "no counterexample" and "no world" are statements about that scope
> and about nothing larger. A probe is a scratch command over the compiled modules, never
> committed; § 6 gives each probe's body in words so that a successor can rebuild it. Nobody has
> acked anything here.

## § 1-how-the-review-was-made

- The order was the brief's: the root documents, `plans/30Z`, both specification documents, the
  diff, and the two accounts were read first; one pass of reasoning with no tool followed
  (§ 2); only then was the solver used. No subagent was used.
- "The old rules" below are the three invalidation rules of `ai/main`'s `311:3.3`
  (`routingInvalidatedBy`, `tokenInvalidatedBy`, `lifecycleInvalidatedBy`), copied word for word
  into the probe module as predicates beside the new definitions, so that one world can be asked
  what each design says of it.
- "A plain world" below is a probe's restriction, stated in § 6: no wrapper, no composite MKey, no
  MCorrespondence, no cell, no entry given whole, and every MKey's chain known and ended at a
  MRoot's MWorld. The solver's first worlds leaned on a composite MKey or a MCorrespondence to
  reach DISJOINT; each finding below rests on the plain form.

## § 2-the-first-judgement-before-the-solver

Set down before any command ran, and kept so that § 3 can be read against it.

- `sus-the-model-is-sound-inside-its-own-frame` (~SUSPECT) — by hand, the persistence law
  reduces to the survival law at the probe's world plus the one new premise, while every at-most
  entry is unmoved and `holds`, `passes`, `affects`, and `dependsOn` are timeless. No
  counterexample inside the written scopes was expected. § 4 holds what came of it.
- `sus-the-movement-premise-carries-the-meaning` (~SUSPECT) — the vouch of a MResolution bounds
  what the answer depended on from above only. The premise of `311:3.6` is the only lower bound.
- `sus-the-new-commands-restate-an-old-law` (~SUSPECT) — the commands that replace
  `law_unstale_route_is_untouched` have the body of the sparing law.
- `sus-two-structural-floors-left-with-the-rules` (~SUSPECT) — a write at or above a key's own
  chain, and a write to the catalog that a name is looked up in, invalidated by structure before;
  now only a voucher's marks decide.
- `sus-the-value-is-near-neutral` (-GUESS) — the old token rule already withdrew every sibling in
  a written store, so the change gives up little that could be reached, and may reach more by
  speech; its default is deader.
- `sus-the-old-design-is-broken-too` (~SUSPECT) — a world was expected in which the old rules keep
  a moved key with every statement true.

Each held, in part. The second and the fourth are the ones that § 3 sharpens into a world.

## § 3-findings

Each finding says what it bears on, which way it cuts, and what it rests on.

### § 3.1-a-fact-is-spared-past-a-write-to-its-names-own-catalog

`fnd-a-fact-is-spared-past-a-write-to-its-names-own-catalog` — +SURE of the worlds; ~SUSPECT of
the weight a sitting gives them. Bears on: correctness. Cuts: against the change; the design that
it replaced has this case right. Rests on: probes `d2`, `d3`, `d4c`, `d4d`, `d4e`, `d4g`; the
fences `levelsOf` (`311:2.9`), `readsThrough` and `survivesBy` (`311:2.6`),
`shellResolvesInTheAmbientInstance` (`311:1.10`), and the third premise of `311:3.6`.

- What every form below shares. A natural MKey is scoped in an MKey, its MParent-Catalog. One
  MSite has a closed at-most set whose one entry is that catalog, and its one MExecution writes
  the catalog's MReferent. The world is plain. Every statement in force is true at the probe, the
  engine's order covers the runtime order, each completion record is true where its MSite
  executes, and no store is among its own contents. Under the old rules the name is stale at each
  MSite after the write.
- Staleness, outside every hole (`d2`, `d3`). The MResolution of the name marks a bystander, and
  the name is not stale. In `d3` the catalog is the MVantage's ambient instance, a route through
  its MReferent passes to the name's, the name moves at the MExecution, and every statement in
  force is true at each instant, as is the engine's axiom about where the shell resolves.
- Sparing past a supplied catalog, outside every hole (`d4e`), thirteen statements in force. The
  bind supplies the catalog. The name yields a root-level MKey beside the catalog, and
  `:guarantees-unique-name` separates those two. The MResolution of the name marks the name, and
  the MResolution of its identity marks the name: the vouch that a name names a thing by that
  thing alone. A fact reads the name, depends on its MReferent, and sits at an MSite that the
  shell arrives at and does not execute. The fact is spared past the writing MSite, and the name
  MRefers to another MReferent there. Every statement but the vouch of a verdict fact is true at
  each instant. (The vouch of a fact whose marked read has moved reads false afterward, by the
  timeless `dependsOn`; `316b` § 9.2 has the persistence law read statements at the probe for a
  like reason.)
- Sparing past the ambient catalog. Outside every hole no such world exists at the scope asked
  (`d4d`): the engine's axiom puts the name's MReferent beneath the catalog's, the fact's own read
  needs `compare()` to read the catalog DISJOINT from the name, and the two together are
  `hole_two_separated_things_reach_one_thing_beneath`. Inside that hole the world exists (`d4c`),
  also with nothing held and nothing affected (`d4g`). In `d4g` the MResolution of the name marks
  its identity and the MResolution of the identity marks itself, which is how
  `311w:3.6.3-a-book-a-link-repointed-and-then-written-through` vouches a path and its inode
  number. The old rules withhold the sparing there as well: their staleness does not wait on what
  that hole asks. A directory keyed as an inode beside the file that it leads to is that hole's
  ordinary case.
- In each of these worlds the one thing false is the movement premise, which no party states.
  `311:0` calls a wrong answer with no false statement behind it a refutation of the model.
- Why the old rules have it right. With no closing act the MParent-Catalog was a MTraversal
  member given whole, so a write to it invalidated; and a closing act that left the ambient
  catalog out was false by its own truth sentence over `passes`, since the axiom puts the catalog
  on the route. The protection was structure plus a statement that the fences could call false.
- Why the new fences admit it. A fact reads through the MResolutions of `levelsOf` its marked
  reads, and `levelsOf` is the yield chain and the identity's chain; a natural MKey's
  MParent-Catalog is on neither. No fence ties what a MResolution depended on to `passes`, to
  `holds`, or to the catalog that the engine itself scoped the name in, so a vouch that leaves
  the catalog out falsifies nothing (§ 3.3). `311:1.6` says of a supplied MParent-Catalog that it
  "claims nothing at any instant in this model".

### § 3.2-a-store-is-written-and-its-member-is-not-stale

`fnd-a-store-is-written-and-its-member-is-not-stale` — +SURE of the world. Bears on: correctness
of the staleness answer, and what the persistence law has to assume. Cuts: against the change,
with a bound that matters. Rests on: probes `c2` and `m2`; `invalidatedBy` (`311:3.3`).

- The world, plain, twelve statements in force. A store is a root-level MKey, and a member is
  identified in it and held by it. A bystander is a second root-level MKey of the store's shape.
  The MResolutions of the member, of the store, and of the bystander each mark the bystander and
  depended on nothing. One MSite's closed at-most set holds the store alone, and its MExecution
  writes the store's MReferent. The member is not stale afterward, and neither is the store's own
  MKey, which is the MSite's own entry. In `m2` both then MRefer to other MReferents, and every
  statement in force is true at each instant.
- The old rules call the member stale in that world, by the token rule, with no speech.
- The bound. A fact that marks the member itself is still not spared past that MSite, in either
  design: `compare()` answers UNKNOWN for a container against what is inside it, and the sparing
  test reads that answer for the fact's own read. So for a key's own chain the sparing consumer
  keeps its structural floor. What the world costs is the staleness answer itself (`compareAt`,
  and the SAME consumer that `311:3.3.1` gives it in prose), and the persistence law, which is
  true of this shape only by its third premise.
- The shape that refuted the old design returns here under a vouch. § 3.9's world is a root-level
  MKey that an MSite writes through and that then moves, not stale under the old rules. With no
  MResolution the new fences make it stale. With a MResolution that marks a bystander they do not,
  and no statement is false.

### § 3.3-the-movement-premise-is-the-only-place-a-resolution-can-be-wrong

`fnd-the-movement-premise-is-the-only-place-a-resolution-can-be-wrong` — +SURE of the mechanics;
~SUSPECT of the reading. Bears on: correctness, and on who answers for a wrong answer. Cuts:
against the claim that the side that withdraws too little is closed; it is closed by default and
by assumption. It does not cut against the idea of a MResolution as a vouched fact. Rests on:
`isTrue[f: VouchedFact, i]` (`311:2.5`), the premise
`everyKeyMovesOnlyWhereAWriteAffectsWhatItsResolutionsDependedOn` (`311:3.6`), the worlds of
§ 3.1 and § 3.2, and the author's own
`kill_unstale_key_refers_as_at_the_probe_by_a_move_that_no_write_accounts_for`.

- The vouch's truth is `dependsOn in markedReads.mRefersTo[i]`: an upper bound. An empty
  `dependsOn` satisfies it under any marks. The book
  `311w:3.6.3-a-book-a-link-repointed-and-then-written-through` vouches two MResolutions that
  "depended on no MReferent", and each MResolution in the worlds of § 3.1 and § 3.2 is vouched
  the same way.
- The lower bound, that the marks cover what the reference in fact rests on, exists only as the
  third premise of one law. No `isTrue` holds it, no party states it, and no normative block says
  that `dependsOn` is the whole of what decides the answer. For a verdict fact nothing could hold
  it, since no fence holds an MState. For a MResolution the model does hold the observable, what
  an MKey MRefers to at each instant, and the premise is the tie between the two.
- Read as a statement about the world's own relation `dependsOn`, the premise is coherent: if
  `dependsOn` is complete and state changes only at writes, the premise follows, and each world of
  § 3.1 and § 3.2 then holds a vouch that is false in the faithful reading. That is the reading
  the design needs. The fences cannot tell it from the unfaithful one, so inside the mechanized
  model those worlds are wrong answers with no false statement.
- Against the design it replaced. The first hole of `ai/main`'s `311:3.6` had the same extent: an
  MKey moves and no write accounts for it. A hole is a held question. The change turns it into a
  premise, which is an answer: such worlds do not exist. `316b` § 7.3 records the same premise as
  one that "nobody signs", and § 8.4 lists it among readings with no typed reaction.
- For the change, measured. The premise is not idle in the law's worlds: a world under all six
  premises holds a fully vouched MKey that moves, beside an MKey that is not stale past a write
  (probe `e`); and one holds an MKey that is not stale, whose MResolutions depended on something,
  past a write that touches none of it (probe `e2`). The law also needs both parts that the change
  added to survival: with the chain through reads removed it has a counterexample at four atoms
  and ten statements, with every level still vouched (probe `i2`) and without (probe `i`).
- The question this leaves for a sitting, with no answer proposed here: whether the lower bound
  belongs in the vouch's own truth, at the price that `316b` § 7.3 names for a ring; in a world
  fact that ties a MResolution's dependence to the catalog and the chain that the engine already
  holds; or in a normative sentence beside the premise, so that the residue is named.

### § 3.4-the-two-resolution-commands-claim-nothing-new

`fnd-the-two-resolution-commands-claim-nothing-the-sparing-law-does-not` — +SURE, by the text of
the commands; the second half +SURE at the scope asked. Bears on: correctness, what a green
means. Cuts: against the count of laws that stand for the new invalidation. Rests on: the four
commands in `311:2.6` and `311:3.3`; probe `h`.

- `law_a_surviving_resolution_is_unaffected` has the body of `law_sparing_is_sound` word for word,
  and its scope, six atoms and nine statements, is inside that law's six atoms and ten. The
  command at five atoms and twelve statements has the body of
  `law_sparing_is_sound_with_a_store_on_the_chain`, at five atoms and seventeen. Every world that
  either new command considers, a command that already existed considers. Each new command adds a
  premise twin, which is worth having, and no claim.
- The survival law at one instant cannot see what the change added to survival. With `survives`
  replaced by "flagged, and the MSite does not disturb this fact" (no chain through reads, no
  level vouched), the law has no counterexample at five atoms and nine statements (probe `h`). So
  the chain and the vouched levels are tested by the persistence law and by pinned books, and by
  nothing else.
- In fairness to the change: the law that left, `law_unstale_route_is_untouched`, was held red at
  twelve statements, and the defect behind that red (`316c` § 4, invalidation read an entry given
  whole by `compare()`) is gone by construction, since invalidation is now the sparing test, which
  reads such an entry by the region test. That red did not leave with its detector only.

### § 3.5-the-persistence-laws-definite-row-holds-no-write-to-a-sibling

`fnd-the-persistence-laws-definite-row-holds-no-write-to-a-sibling` — +SURE at the scopes asked.
Bears on: correctness, what a green means. Cuts: against reading the one definite row of the
persistence law as covering the shape that the product's survival tier lives in. Rests on: probes
`j1`, `j2`, `j2b`, `j2c`, `k1`, `k2`, `k4`.

- The persistence law has one definite result: no counterexample at five atoms and eleven
  statements. The command at thirteen is unmeasured (`316a` § 15.4).
- At five atoms and eleven statements, under the law's premises, no world holds an MKey that is
  not stale past a write to another MKey of its own store (probe `j2`, no world). At twelve
  statements such a world exists, and at thirteen (probes `j2b`, `j2c`). Twelve is also the hand
  count for the plain form: a `:primary-of`, a `:root`, an `:identified-in`, a name warrant, two
  supplied MParents, two MResolutions, a closed may-read set, the entry, its completion record,
  and a finished record.
- So the definite row has never met the stage-five shape: a member of a store kept past a write
  to a sibling. A write given whole does fit at eleven, with root-level MKeys (probe `j1`).
- The arithmetic behind it, +SURE by the signatures: an MKey, a MRoute, and a MRoot's MWorld are
  all levels, and five atoms are five levels. Every MVantage has a MRoute, and a readset whose
  chain ends at the MRoute is ⊤. So at five atoms a world in which anything survives a write holds
  a MRoute, a MRoot's MWorld, and at most three MKeys, the written entry among them. (The one way
  round is an MKey with no MParent that reads DISJOINT through a composite MKey or a
  MCorrespondence, which is how the solver's first worlds seated a fourth.) A path, its
  inode, its filesystem, a directory that the path's MResolution marks, and a second file that is
  written are five MKeys. The row cannot hold a name that is read through a second name inside a
  store.
- Two smaller claims were asked beside the author's row, each restricted to plain worlds. With one
  MExecution, at five atoms and thirteen statements: no counterexample (`k1`), and a world of that
  kind holds a member not stale past a write to its sibling while a fully vouched MKey moves (the
  twin). With one MExecution at sixteen statements: no counterexample (`k4`). With at most two
  MExecutions, at fourteen statements: no counterexample (`k2`); a world of that kind holds two
  MExecutions that write, an MKey that moves at the first, and an MKey not stale after the second,
  and none holds, besides those, a store above the kept MKey and a fully vouched MKey that moves;
  by hand, three MKeys do not seat that. Without the plain restriction the form with one
  MExecution timed out at 300 s (`k3`). None of these stands in for the command at thirteen
  statements, which is owed.

### § 3.6-six-books-hold-no-resolution-and-every-site-invalidates-every-key

`fnd-six-books-hold-no-resolution-so-every-site-invalidates-every-key` — +SURE, at each book's
own pinned scope. Bears on: correctness, what a green means. Cuts: against the register of books
as a test of invalidation. Rests on: the outcome lines of `311w` 2.6.2, 2.6.3, 2.6.4, 2.10.2,
3.3.2, and 3.6.2; probe `x`.

- In each of those six books nobody vouches a MResolution. `invalidatedBy` then holds of every
  MSite and every MKey by its first case, whatever the MSite writes, and no fact survives any
  MSite. Asked of each book under its own run, that has no counterexample, and each book's world
  exists (probe `x`).
- What each book showed before, it no longer shows. The reboot book's pids are stale after the
  first `kill -0` as well as after the reboot. The loop book's `test` invalidates as its `ln`
  does. In `311w:2.6.4` the recorded answer moved from "the status path is not stale" to "the
  status path is stale". `311w:2.6.2` still says in its commentary that every reason for a
  collision but one is removed and that the answer isolates that one; a second reason now holds,
  and the book was not edited.
- The author records the cause for four of the six (`316b` § 9.1, § 9.3). The consequence is put
  here: after the change, the books that can go red on the logic of invalidation are
  `311w:2.6.5`, `311w:3.3.3`, and `311w:3.6.3`, with the two withheld-statement pins of
  `311w:2.6.6` and `311w:2.6.7`. `30Z:loop-refuted-shapes-stay-as-checks` treats the register as
  the regression suite.

### § 3.7-normative-sentences-that-the-fences-no-longer-carry

`fnd-normative-sentences-that-the-fences-no-longer-carry` — +SURE, by the text and by the world of
§ 3.2. Bears on: correctness, a law saying what its prose says. Cuts: against the change as
merged; each item is a retune or a design question, per `30Z:pos-mechanical-trumps-prose`.

- `311:3.3.1`, normative and unchanged: "Every MKey-Primary scoped in a lifecycle-written MKey
  names a new MReferent afterward"; cells whose MFullyQualifiedKeys pass through such an MKey "are
  new and unmeasured"; and ""Keyed by Boot" and "invariant across Boot" are the shape of the
  MFullyQualifiedKey, not declarations." `311:1.1.1`: "An MReferent does not survive a lifecycle
  write to what it is scoped in", citing `311:3.3`. `311:4.2`: the shape of a cell's
  MFullyQualifiedKey decides whether a lifecycle write collides with the cell, "and no
  declaration decides it", citing `311:3.3`. In the fences of `311:3.3`, invalidation reads no
  chain: § 3.2's member is not stale after a write to its store. The sentences stay true of the
  sparing test's own read, through `compare()`.
- `311:1.6`'s translation block still says that whether the catalog is on the route to the MKey's
  MReferent "is a held hole (3.3-invalidation-three-mutator-species)". That hole,
  `hole_natural_key_catalog_off_the_route`, left with the law that excluded it, as two more did,
  and the first hole of `311:3.6` became a premise. So `311` holds four holes where it held eight
  because a law left and a question became an assumption. `316b` § 2.2 holds the human's reading
  of one route hole as an artifact of that law, "acked slightly, and not dug into yet"; no ledger
  read for this review holds a ruling on any of the three. § 3.1 is the catalog's question, still
  open.
- `311:3.5.1`, normative: "Every invalidated conclusion names the writeset that invalidated it."
  The first case of `invalidatedBy` names no writeset, and holds of an MSite that writes nothing.
- `311:3.5`'s support functions name no MResolution, and `311:5.2` has no row for the vouch of a
  MResolution, the newest statement whose falsity costs a wrong sparing. The author records the
  indexes of `311` § 5 as not done (`316b` § 9.3); the support functions are not recorded.
- `311:1.7`'s translation block says "The marked reads of a MResolution are the MKeys whose
  MReferents the lookup read." No fence says it; `fw-translation-matches-exclusively-and-precisely`
  of `plans/30Z` asks that no sentence say what the fences do not.
- `311:3.2.1` and `311:4.2` keep every SAME but the sentinel's as unflagged. A key now stays not
  stale past any MSite only under the flag, so `compareAt` answers UNKNOWN for every pair at every
  MSite that another MSite may execute before, with the flag off. `316b` § 8.2 holds the typed ack
  of the flag inside survival; the two sentences were not retuned to it. No fence but `sparedBy`
  consumes staleness, so no law moves.

### § 3.8-inside-one-store-a-fact-is-spared-only-where-each-store-marks-a-bystander

`fnd-inside-one-store-a-fact-is-spared-only-where-each-store-marks-a-bystander` — +SURE of the
worlds; ~SUSPECT of the reading. Bears on: value. Cuts: both ways. For the change against the
design it replaced, which could not reach this at all. Against the product's stage five as either
design stands. Rests on: probes `f`, `b2`, and the three variants `v1`, `v2`, `v3` of
`311w:2.6.3`.

- The shape is USER_STORY stage 5: a fact about one MKey of a store, and an MSite that writes
  another MKey of the same store.
- Under the old rules no speech reaches it: a write to any member withdraws every member's MToken
  (`312f` § 12 holds that as an acked problem). `311w:2.6.3` recorded "not spared" before the
  change and records it after.
- Under the new fences it is reachable. A world holds a fact spared past a write to a sibling in
  one store, with every statement true, outside the sparing holes (probe `f`, five atoms and
  sixteen statements); a plain world holds a member not stale past such a write where the old
  rules call it stale (probe `b2`). In both, the solver's way through is one and the same: the
  MResolution of the store marks the member that is read.
- The specification's own stage-five book, `311w:2.6.3`, pinned three ways with a MResolution
  added for the status path, its inode, the filesystem, and the boot. Where each level marks
  itself, `compare()` answers UNKNOWN for the written list file against the filesystem and against
  the boot, the MSite disturbs both stores' MResolutions, and the fact is not spared, while the
  write affects nothing that the fact depended on (`v1`). Where the filesystem and the boot each
  mark the status file's inode, the fact is spared (`v2`). Where the filesystem marks that inode
  and the boot marks itself, the fact is not spared (`v3`).
- The reading. A store's MResolution that marks the store collides with every write beneath the
  store, by the container answer of `compare()`. The natural vouch for a level is the one the
  specification's own books use for a leaf, "names a thing by that thing alone", and for a store
  that vouch is the old token rule again. So nothing is spared beneath a store until each store
  on the chain, the boot included, marks something that no write beneath it touches. `316b`
  § 7.1 put the same thing as a first step (key each level's own entry as an ordinary thing beside
  it), and it is not built. Until it is, the change moves stage five inside a filesystem from
  "no speech reaches it" to "reached by a vouch whose honest spelling does not exist yet".
- By count: the book of two volumes spares at nine statements where it spared at eight; the
  author's hand count for a spared fact with one store on its chain went from thirteen to sixteen
  (`311:2.6`, the Scope paragraph).

### § 3.9-the-old-rules-keep-a-root-key-that-an-msite-writes-through

`fnd-the-old-rules-keep-a-root-key-that-an-msite-writes-through` — +SURE of the world. Bears on:
correctness of the design that the change replaced. Cuts: for the change. Rests on: probe `a2`.

- The world: a root-level MKey of a `:root` shape; one MSite whose closed at-most set is that MKey;
  its MExecution writes the MKey's MReferent; the MKey then MRefers to nothing. Six statements are
  in force, each true at the probe. No old rule makes the MKey stale. The new fences make it
  stale, since nobody vouched its MResolution.
- So the loss that the author concedes as "roots lose their free pass" (`316b` § 2.1) is not a
  loss of value: what the old rules gave a root-level MKey was a wrong answer.
- The old first hole excluded this world from the old persistence law. The old design was green
  there by exclusion.

### § 3.10-a-book-pins-more-than-the-ack-that-it-cites

`fnd-a-book-pins-more-than-the-ack-that-it-cites` — +SURE of the texts; +SURE of the probe at
the scope asked. Bears on: value, and on what was acked. Cuts: against one pin of the change.
Rests on: `316b` § 8.4, `316a` § 15.6, `311w:2.6.6`; probe `n`.

- `316b` § 8.4 holds, as the human's position in the conductor's words, acked for now: "an
  MResolution that nobody vouched is dead after an unmodeled command". `316a` § 15.6 cites that
  line for `311w:2.6.6-a-book-two-volumes-and-nobody-vouches-the-id`, and adds: "An MSite that
  writes nothing invalidates the id too." The book's first MSite is a modeled command with a
  closed and empty at-most set. The same section declines two other books "since each would pin a
  design that nobody ruled".
- The stronger behaviour is not needed for the law at the scope asked. With invalidation asked
  only of an MSite whose writeset is ⊤ or holds a member, and with one premise more, that no MKey
  moves at an MExecution that writes nothing, the persistence law has no counterexample at four
  atoms and ten statements, and a world under those premises holds an unvouched MKey that the
  committed fences call stale and the narrower reading does not (probe `n`). That premise is
  `314a:rul-host-state-changes-only-at-book-actions`, which the first build took as a premise
  (`316b` § 6.1) and which the second keeps only for an MKey whose every level is vouched.
- The reach of it: a book's read-only commands that really run (a guard, a `test`, a query) each
  invalidate every MKey that has an unvouched level. Before the change an MSite with a closed and
  empty writeset invalidated nothing.

### § 3.11-one-lookup-says-its-route-twice-under-two-truth-sentences

`fnd-one-lookup-says-its-route-twice-under-two-truth-sentences` — ~SUSPECT. Bears on: value, the
authorship that the design asks for. Cuts: against the change; the author names it as the largest
departure and the human has it marked to dig into (`316b` § 8.4). Rests on: `311:1.7`, `311:2.5`,
`311:2.9`; no world.

- The members that a lookup crossed are emitted and closed for the region test, true over
  `passes`. What the lookup read is marked on its MResolution for invalidation, true over
  `dependsOn`. For a path both are the directories on the way. One owner says one thing twice,
  no fence compares the two, and § 3.1 is a world where the first relation holds the catalog and
  the second leaves it out.
- A primary MScheme's `resolve()` is the identity (`311:3.1`), and a cell's MSort has no
  `resolve()` at all (`311:1.2`); each now owes a vouched MResolution per MKey, from a body that
  the model does not have. `316b` § 9.2 records the cell's as a reading.

### § 3.12-a-facts-topic-need-not-be-among-its-reads

`fnd-a-facts-topic-need-not-be-among-its-reads` — +SURE of the world; -GUESS that a real body
makes it. Bears on: correctness of the merged model; it predates the change. Rests on: probe `t`.

- A world under the six premises of the persistence law holds a fact that is spared past an
  MSite at whose MExecution the fact's own topic moves. The topic is no marked read of the fact,
  and the sparing test asks staleness of the readset only. No fence says that a fact's topic is
  among its marked reads; every book makes it so by hand.

### § 3.13-the-lock-beside-the-document-belongs-to-the-old-text

`fnd-the-lock-beside-the-document-belongs-to-the-old-text` — +SURE, by the files. Bears on:
correctness, what a green means. Cuts: against reading any result of this build from the tree.
Rests on: `specs/311-identity.lock.json` and `specs/311w-identity.tests.lock.json`, which the
branch does not change.

- `311`'s header says that the results of every command are in the lock beside it. The lock on the
  branch is `ai/main`'s. It holds rows for `law_unstale_route_is_untouched`, which the document no
  longer has. For `law_unstale_key_refers_as_at_the_probe` at thirteen statements it holds
  "no-counterexample": the old law's result, under a name and a scope that the new law keeps. The
  new law at that scope is unmeasured (`316a` § 15.4).
- The row's key moved with the text, so a check would hold the row as open, and the author
  records "any lock" as not done (`316b` § 9.3). Every result of this build is prose in `316a`
  § 15.4, one run each on CI's pricing lane. Nothing mechanical in the tree says what the
  commands of this build returned.

## § 4-attacked-and-not-broken

- `nob-the-persistence-law-inside-its-frame` — no counterexample was found, and the hand reduction
  of § 2 gives a reason to expect none: with every at-most entry unmoved and the world relations
  timeless, survival at a later instant is survival at the probe's world. The restricted forms of
  § 3.5 found none (`k1`, `k2`, `k4`). The law has teeth for both parts that the change added
  (probes `i`, `i2`). What this does not reach is § 3.5: at five atoms, three MKeys.
- `nob-the-re-encoding-moved-no-meaning` — each of the six tabulations of `311:2.6` and `311:2.9`
  and the two tables of `311:3.2` was read against the body that it replaced in `ai/main`. Each is
  the graph of a total function read back by a join on the same arguments. No definition reads
  `univ` or `iden`, and every `*` is joined at once, so the atom of the removed `Tables` signature
  changes nothing. One check asked that each table equal the body it replaced, for every MSite
  and every pair of MKeys: no counterexample at four atoms and ten statements (probe `q`), which
  adds little to the reading. No changed meaning was found.
- `nob-the-sparing-law-is-not-starved-of-the-region-laws-red` — the region law is held red at
  twelve statements (`316c` § 3). The worry was that the sparing commands are green only because
  that world does not fit beside a spared fact. It does not hold: in that world `compare()` reads
  the two MKeys DISJOINT while one MReferent is beneath the other, which is inside
  `hole_two_separated_things_reach_one_thing_beneath`, and the sparing law is asked outside it.
  Measured: asked outside that hole as well as its own two, the region law has no counterexample
  at five atoms and twelve statements (probe `r`). That hole carries much of the sparing law, and
  it predates the change.
- `nob-the-flag-inside-survival-withdraws-no-elision-in-the-fences` — on `ai/main` a fact was
  spared past an MSite only under the flag already. The change adds the flag to staleness, and
  only `sparedBy` consumes staleness.
- `nob-the-movement-premise-is-not-idle` — § 3.3, probes `e` and `e2`.

## § 5-suspicions-of-the-brief-that-do-not-hold

- That the merged model is unsound inside its own premises: not shown. What § 3.1 to § 3.3 show is
  that one premise is doing work that the old design did by structure, and that the fences cannot
  call the offending vouch false.
- That the re-encoding for speed changed a meaning: not shown (§ 4).
- That the green results are empty: partly. The survival and sparing greens are what they were on
  `ai/main`. What is thin is everything new: two commands that restate a law (§ 3.4), one definite
  row of the persistence law that cannot seat the stage-five shape (§ 3.5), and six books that no
  longer discriminate (§ 3.6).
- That what the change threw away was worth keeping: mostly not. The root-level free pass was a
  wrong answer (§ 3.9). The lifecycle law said nothing that the token rule did not. The red of the
  law that left is repaired by construction (§ 3.4). The token rule's floor survives where it
  matters to sparing (§ 3.2). One thing was worth keeping and is gone: the catalog as a floor of
  every looked-up name, with a truth sentence that made its omission false (§ 3.1).
- That a product built on it is no longer worth using: not shown against the design it replaced.
  By the specification's own books, and the book that shows the held hole's wrong sparing aside,
  the survival tier spared in one book before the change and spares in that book and one more
  after it, each over root-level MKeys in one MScheme; neither design spares inside a filesystem
  with speech that exists (§ 3.8). The change raises what the default costs (§ 3.8, § 3.10) and,
  alone of the two, leaves a way to say the true dependence of a store.

## § 6-the-probes

Each probe is one command in a module that opens the compiled `species` of `311`, or a copy of one
compiled book of `311w`. "The six premises" are those of `law_unstale_key_refers_as_at_the_probe`
with `outsideThePersistenceHoles`. "Old stale" is the old rules' `staleAt`, rebuilt as § 1 says.
A plain world is as § 1 says, with one MExecution unless the row says otherwise. A scope is
written as atoms, then statements.

| probe | what it asks | scope | result |
| --- | --- | --- | --- |
| `a2` | the six premises, with the second hole of `ai/main`'s `311:3.6` excluded in place of the narrower one; no wrapper, no composite MKey, no entry given whole, one MExecution; a root-level MKey of a `:root` shape is the MSite's one closed entry, the MExecution writes its MReferent, the MKey moves; not old stale, and stale by the new fences | 5, 10 statements | a world |
| `c2` | the six premises, plain; the MSite's one closed entry is a store, the MExecution writes it; a member that the store holds is not stale, and is old stale | 5, 13 | a world |
| `m2` | as `c2` with the movement premise dropped, every statement true and the axioms holding at each instant; the member moves | 5, 13 | a world |
| `d2` | the six premises, plain; a natural MKey scoped in the ambient catalog; the MSite's one closed entry is the catalog and the MExecution writes it; the name is not stale, and is old stale | 5, 13 | a world |
| `d3` | as `d2` with the movement premise dropped, every statement true and the axioms holding at each instant; the name moves | 5, 13 | a world |
| `d4`, `d4a`, `d4b` | as `d3`, and a fact in force reads the name, depends on its MReferent, sits at an MSite that the shell arrives at and does not execute, and is spared past the writing MSite; every statement true at each instant | 5, 14; 5, 15 | no world: the fact's own vouch reads false once its marked read has moved, so the three ask too much |
| `d4c` | that fact and that sparing, with every statement true at the probe and every statement but a verdict fact true at each instant; the ambient catalog; inside the one-thing-beneath hole and outside the other persistence holes | 5, 15 | a world |
| `d4d` | as `d4c`, outside every persistence hole | 5, 15 | no world |
| `d4e` | as `d4d` with the catalog supplied by a seat and not ambient | 5, 15 | a world |
| `d4f` | as `d4c` with nothing held, nothing affected, and one route only, from the catalog's MReferent to the name's | 5, 15 | no world; mis-posed, since the axiom at the later instant needs a second route, so it says nothing |
| `d4g` | as `d4c` with nothing held and nothing affected, routes free | 5, 15 | a world |
| `e` | the six premises; some fully vouched MKey moves; some MKey is not stale at an arrival past a write | 5, 11 | a world |
| `e2` | the six premises; an MKey not stale whose MResolutions depended on something, past a write that touches none of it; some fully vouched MKey moves | 5, 11 | a world |
| `i` | the persistence law with invalidation read as "a level unvouched, or a MResolution of a level disturbed or unflagged" (no chain, no vouched levels read through) | 4, 10 | counterexample |
| `i2` | as `i` with every level read through still required to be vouched | 4, 10 | counterexample |
| `h` | the survival law at one instant with `survives` read as "flagged and not disturbed" | 5, 9 | no counterexample |
| `j1` | the six premises; an MKey not stale past a write by an MSite with an entry given whole | 5, 11 | a world |
| `j2` | the six premises; an MKey not stale past a write by an MSite one of whose entries is another MKey with the same MKey for MParent | 5, 11 | no world |
| `j2b`, `j2c` | `j2` at twelve and at thirteen statements | 5, 12; 5, 13 | a world; a world |
| `k1` | the persistence law in plain worlds of one MExecution | 5, 13 | no counterexample; a twin with a sibling written and a fully vouched MKey moving has a world |
| `k2` | the persistence law in plain worlds of at most two MExecutions | 5, 14 | no counterexample; a twin with two writing MExecutions, a move at the first, and an MKey not stale after the second has a world; a twin that also asks a store above that MKey and a fully vouched mover has none |
| `y` | a MRoute, a MRoot's MWorld, and four MKeys | 5 | no world |
| `k3` | the persistence law in worlds of one MExecution, not plain | 5, 13 | timeout at 300 s; unmeasured |
| `k4` | `k1` at sixteen statements | 5, 16 | no counterexample |
| `r` | the region law with the one-thing-beneath hole excluded beside its own two | 5, 12 | no counterexample |
| `b2` | the six premises, plain; two members held by one store; the MSite's one closed entry is one member, written; the other is not stale, and is old stale | 5, 15 | a world |
| `f` | at one instant, every statement true, axioms, outside the sparing holes; a fact that reads one member of a store is spared past an MSite whose one entry is another member, written | 5, 16 | a world |
| `n` | the persistence law with one premise more, that no MKey moves at an MExecution that writes nothing, and with invalidation asked only of an MSite whose writeset is ⊤ or holds a member | 4, 10 | no counterexample; its twin has a world |
| `t` | the six premises; a fact in force is spared past an MSite at whose MExecution its topic moves | 5, 11 | a world |
| `q` | each table equals the body it replaced, for every MSite and every pair of MKeys | 4, 10 | no counterexample |
| `v1` | `311w:2.6.3` with a MResolution for the path, the inode, the filesystem, and the boot, each store marking itself: the fact is not spared, and the MSite disturbs the filesystem's and the boot's MResolutions | the book's | the world exists; no counterexample |
| `v2` | the same with the filesystem's and the boot's MResolutions marking the read file's inode: the fact is spared | the book's | the world exists; no counterexample |
| `v3` | the same with only the boot marking itself: the fact is not spared | the book's | the world exists; no counterexample |
| `x` | in each of six books, under the book's own run: no MResolution is in force, every MSite invalidates every MKey, and no fact survives any MSite | each book's | each world exists; no counterexample in any of the six |

The first forms of `c2`, `m2`, `d2`, and `b2`, without the plain restriction, also returned
worlds; each reached DISJOINT through a composite MKey or a MCorrespondence beside an MKey with no
MParent. Those worlds are not relied on. They do show one thing that predates the change:
`readsetMemberIsTop` reads a marked MKey whose chain ends at the MRoute as ⊤, and reads one whose
chain ends at an unknown link as no ⊤ (-GUESS that it matters; `311:2.5`'s translation names the
MRoute only).

## § 7-limits

- Five atoms or fewer in every probe over the laws, by the brief. The variants `v1` to `v3` and
  the six checks of `x` ran inside copies of compiled books at each book's own ceiling, up to
  eight, with every atom pinned; each command took about a minute. Several findings are worlds, which
  need no larger scope, and each "no counterexample" and "no world" is about its scope alone.
- The old rules were rebuilt as predicates over the new compiled modules. The old documents were
  not compiled, and no old law was run.
- The author's equivalence checks for the re-encoding, and CI's measurements, were not repeated.
- No world was sought for a ring of two MResolutions, for a cell's MResolution, or for a wrapper.
- `311w`'s books were read at their outcome lines and their diff; no book was read in full.
