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

## § 3-logical-time-indexed

2026-11-29, a successor conductor (Fable 5.2), the human present for the direction and away for
the build.

### § 3.1-the-direction

- Four encodings were put: time kept in prose; Alloy's native `var` time; the harness's lines as
  instants; a plain index of the probe and MExecutions. The conductor recommended the fourth.
- **[TYPED]** "Ack several (preferably many) granular commits, ack an approach that is more
  granular than lines, but nack builders. This is main-context, Fable work; you do it yourself."
- **[TYPED]** "You may edit under specs."
- **[TYPED]** on locks: "I would gently lean towards a single lock-pass for this; there's a lot of
  incomplete/unacked/held work, so to some extent, there isn't really a healthy, complete spec to
  carefully stepwise-mutate."
- **[TYPED]** on what the build may raise: "Where this process yields *actual design questions*
  about epistemics and Dorc's language-design, that will need to be tabled/holed along with
  everything else that's pending. Endeavour to minimize that, as much as possible, though; this
  is already a mountain of owed work."
- **[CONDUCTOR]**, put and not answered: every engine answer is computed from knowledge taken at
  the probe and consumed at one later position, so a law about staleness spans exactly two
  instants.

### § 3.2-the-edits

- "(AI dsn new) Index what a key refers to by instant, every law asked at each":
  `311:1.11.3-instants-and-their-order` declares the probe and the MExecutions with a
  hand-written strict total order. `mRefersTo` gains the instant. Every truth predicate, the two
  conjunctions over them, the engine's axiom, and the five holes that read `mRefersTo` take an
  instant; every law and twin is asked at each instant. No engine definition changed: the walk,
  `compare()`, the writeset, the region test, and the three invalidation rules are as they were.
  The sig names `Instant` and `ProbeInstant` are fence names; no model term was minted.
- "(AI dsn new) State persistence across instants, red until one new hole names the gap", then
  "(AI dsn fix) Drop four hole exclusions the persistence law holds without":
  `311:3.6-a-key-not-stale-refers-as-at-the-probe`. Two named premises: each MSite executes at
  most once in line order; no MKey moves where no line writes
  (`314a:rul-host-state-changes-only-at-book-actions`). One law: an MKey with a known chain that
  is not stale at the line of an MExecution MRefers there to what it MRefers to at the probe.
  One new hole: `hole_a_key_moves_and_the_site_writes_nothing_its_lookups_name`.
- "(AI dsn new) Kill persistence by each invalidation rule; the reboot book's world now changes":
  three kills and the hole's witness in `311w`; the reboot book pins three MExecutions, and its
  pid MKeys MRefer to nothing after the reboot.

### § 3.3-measurements

AI-run, Windows, glucose, each solved fresh.

- The index alone, hot tier: of the specification's 31 commands, 25 returned a definite result
  and each equals the committed lock; 6 timed out at 120 s (the store-on-the-chain sparing law
  and its twin, the exclusion-readings law, the region law, the DISJOINT law of `compare()`, and
  the untouched-route law). Primary variables grew by about 6 %.
- The tests document after every edit of § 3.2, hot tier: of 99 commands, 80 returned a definite
  result that equals the committed lock; none returned a definite result that differs. Four rows
  are new to the lock (the new hole's witness, two of the three new kills, and
  `kill_same_is_sound_declares_cell`), and one row of the lock is gone (the cell hole's witness),
  so the committed lock predates § 1.3's edit. Eight timed out at 120 s, among them every command
  of the two stage-five books that name the index and the list file, and seven were deferred.
- The persistence law, at 5 atoms and 13 statements, about 270 s: no counterexample outside three
  holes (the new one, the region hole, and the one-thing-beneath hole); its twin is satisfiable.
  The hole's witness is satisfiable. With the token rule removed the law has a counterexample,
  and with the routing rule removed it has one. The kill that removes the lifecycle rule did not
  finish in 500 s.
- `fnd-nine-statements-starved-the-first-green` — at 9 statements the law had no counterexample
  and its twin had no instance. At 13 the twin has an instance, and that instance was a
  counterexample to the law as it then stood.
- The law was first asked outside seven more holes, each added for a counterexample met while
  the new hole had a narrower shape. Asked again with each removed, and then with four removed
  together, it has no counterexample; those four were dropped.

### § 3.4-readings-and-findings-unacked

All **[CONDUCTOR]**. Each reading is marked UNACKED in `311:3.6`.

- `read-six-species-speak-about-the-probe` — the persistence premises hold the closing act,
  `alias nothing-else`, the `looked-up-in` record and its closure, the verdict fact, and `:yields`
  true at the probe only; a completion record at the MExecutions of its line; every other
  statement at every instant. Held at every instant, a vouch is false at each instant after its
  topic moves, and the premise then removes every world in which a fact's key moves. A supplied
  MParent was tried at the probe only: the law then has a counterexample in which an MKey comes
  to MRefer to a thing in a store that is not its MParent's.
- `read-the-law-is-asked-of-known-chains` — an MKey with no identity or no known chain has no
  MKey above it and no MTraversal member, so no rule can make it stale; every consumer already
  declines it.
- `read-only-the-reference-is-indexed` — `holds`, `owns`, `affects`, and `passes` are timeless,
  so each reads as "at some instant".
- `fnd-nothing-says-what-a-reference-rests-on` (+SURE of the counterexamples) — with every
  statement true, the world may move any MKey across any MExecution whose line writes anything.
  The rules of `311:3.3` invalidate an MKey only for a write to an MTraversal member or to an
  MKey above its identity. The hole holds the difference: a move after a line that wrote none of
  those. Shapes the solver returned inside it: an MKey of a store moves when the line writes
  that MKey's own MReferent; an MKey that MRefers to nothing at the probe comes to MRefer, its
  closing act being true of nothing; a natural MKey moves to a thing that a written thing holds;
  a write to a keyless thing beneath a whole-marked entry affects the store. This is the token
  item of `312f` § 12 as worlds. No statement in the model closes it; a closure of that kind
  would say that an MKey's reference rests on nothing else.
- `fnd-an-mkey-scoped-in-a-world-is-never-stale` (+SURE of the fences) — the lifecycle rule reads
  the MKeys strictly above an identity, and the token rule the same. An MKey scoped directly in
  an MWorld, with no MTraversal member, is stale after no line, a line with an unclosed at-most
  set included. The translation of `311:3.3` says that such a writeset touches "every
  MRoot-adjacent MKey". The case is inside the new hole.
- ~SUSPECT, from the fences and the unfinished kill: the token rule invalidates every MKey that
  the lifecycle rule invalidates.

## § 4-the-review-of-the-time-edits-and-what-it-changed

2026-11-29. **[TYPED]** "you're authorized a 1-fable, 2-astra 'adversarial-crosscheck'/'foreign-models'
dispatch to review your own work." Three clean-context lanes, run one after another and read
together: GPT-6-Astra neutral, GPT-6-Astra adversarial (both read-only, no solver), and Fable
adversarial (with solver runs). Each read the documents at "(AI dsn fix) Drop four hole
exclusions the persistence law holds without". Their reports were not kept. Everything below is
a lane's finding as delivered, with the conductor's check beside it; none is acked. § 3.2 to
§ 3.4 describe the law before this section's edit.

### § 4.1-what-the-lanes-found

- All three: the threading changed no single-instant law, truth predicate, hole, kill, or book,
  and no engine definition. **[CONDUCTOR]** agrees with § 3.3's measurement.
- `fnd-a-stale-written-key-is-compared-as-fresh` (Fable, with a solver instance; Astra neutral,
  predicted) — the invalidation rules decide what a line's write touches with the timeless
  `compare()`, also when the written MKey is itself stale at that line. A line re-points a path;
  a second line writes through the path; an MKey that names the new target by its own key moves
  and is stale after neither line. In sh: `ln -sf other /srv/a; truncate -s 0 /srv/a; test -s
  other`. The law of § 3 did not go red on it because it excluded the one-thing-beneath hole at
  every instant, and that hole's fence also holds where two DISJOINT MKeys MRefer to one
  MReferent; at a later instant that exclusion assumes that no DISJOINT is ever false.
  **[CONDUCTOR]** +SURE: at four atoms, with that hole excluded at the probe only, the law has a
  counterexample of this family in which the moved MKey is a traversal member that another MKey's
  lookup names.
- `fnd-the-one-thing-beneath-sentence-said-two-referents` (Fable; Astra neutral) — the hole's
  translation said two MReferents; its fence's closure is reflexive. The four exclusions that
  § 3.3 reports as dropped were unneeded only because this hole's reflexive case covered them.
- `fnd-five-persistence-premises-were-idle` (Fable, with a solver run) — the law of § 3 needed
  only the order of lines, a completion record true where its line executes, and the hole
  exclusions. Every other statement's truth, the engine's axiom, the two acyclicity premises, and
  "no MKey moves where no line writes" changed no result; the last is a case of the hole.
  `read-six-species-speak-about-the-probe` therefore decided nothing.
- `fnd-the-first-hole-left-out-placing-routes` (all three) — the hole's named MKeys omitted the
  `looked-up-in` records, which the routing rule reads.
- `fnd-the-reboot-book-is-inside-the-first-hole` (Fable, with a solver run; Astra adversarial) —
  the boot's MKey moves, is stale at no line, and its lookups name no MKey. Fable: the hole also
  holds the plainest case, a line that writes the MReferent of the very MKey it names.
- Astra adversarial: `:observer-independence` read at a later instant compares a fact's fixed
  dependence with what the observer's MKey MRefers to then; a MCorrespondence held true at every
  instant removes every world in which one side moves; `compare()` can read SAME through a
  MCorrespondence for an MKey with no known chain, so `read-the-law-is-asked-of-known-chains`
  rested on a false sentence.
- Both Astra lanes and Fable: the twin asked for no move; the kill that removes the lifecycle
  rule cannot be satisfied, since by the definitions the token rule invalidates whatever the
  lifecycle rule invalidates; one sentence about unsatisfiable kills overclaimed; several new
  sentences were passive or over twenty-five words; the per-section sentence "each law is asked
  at every instant" covered laws that read no instant.
- Found in changed sections and left as they were: a verdict fact that marks no read is true
  whatever it depended on, which its translation does not say; the composite hole's fence holds
  where one of the two composite MKeys MRefers to nothing, and its sentence says two MReferents.

### § 4.2-the-edit

"(AI dsn fix) Cut persistence to the premises it uses; name the stale-compare gap the reviews
found":

- The persistence premises are two: each MSite executes at most once in line order; every
  completion record is true where its line executes. The law is asked of every MKey.
- The first hole's named MKeys gain the `looked-up-in` records, and an MKey whose lookup read set
  is open is in the hole only after a line that writes nothing.
- A second hole, `hole_an_invalidation_rule_reads_a_key_that_has_moved`: at an MExecution, a
  may-write entry of that line, or an MKey that some lookup names, MRefers to other than at the
  probe. A form that reads `staleAt` did not finish in 500 s at four or five atoms; this form
  reads the world only and is wider than the gap.
- The one-thing-beneath hole is excluded at the probe only, and its translation states its three
  cases.
- `law_lifecycle_rule_invalidates_only_what_the_token_rule_invalidates` replaces the third kill.
- The twin asks for a move. Each hole's witness asks for a world inside that hole, outside the
  others, where the law's conclusion fails. The static books pin no MExecution. The reboot
  book's last line states that its world is inside the first hole.

### § 4.3-measurements-after-the-edit

AI-run, Windows, glucose, each solved fresh, 5 atoms and 13 statements unless said.

- The persistence law: no counterexample, 236 s. Its twin: satisfiable.
- Each of the two hole witnesses: satisfiable. The kill without the token rule and the kill
  without the routing rule: satisfiable.
- The lifecycle law, at 6 atoms: no counterexample; its twin: satisfiable.
- The reboot book and `two_files_scoped_in_the_route`, hot tier: every line has no
  counterexample. Three of the four commands of `stage_five_the_index_given_whole` time out at
  120 s, as they did before the static books pinned no MExecution.
- Not run after this edit: every other command of both documents.

### § 4.4-the-design-questions-held

**[CONDUCTOR]**, each held as a hole or a mark in `311:3.6` and ruled by nobody.

- `ask-what-a-reference-rests-on` — the first hole. Whether an MKey's reference can rest on
  anything its lookups do not name, and who says that it cannot. The MKey's own MReferent is the
  nearest case: no rule makes an MKey scoped in an MWorld stale when a line writes what it
  MRefers to.
- `ask-what-a-rule-owes-for-a-key-that-moved` — the second hole. The rules read `compare()` and
  never `compareAt`, and staleness does not pass from a traversal member to the MKey whose lookup
  crossed it.
- `ask-does-the-lifecycle-rule-do-anything` — in the fences it adds nothing to the token rule.

## § 5-book-order-and-runtime-order

2026-11-29, the same conductor, the human present.

### § 5.1-rulings-and-acks

- **[TYPED]** "Ack that lines still exist as a concept, that makes perfect sense; some statements
  and truths are about line-order, and correctly so, as they describe what a user typed, which
  is a very concrete thing that exists."
- **[TYPED]** on the harness's unit: "let's stick with MSites and MExecutions, with no mention of
  'line' in the spec." And: ""Line" in the spec means site, I suspect. Potentially a naming
  oversight. It's *book-order* vs. *runtime-order* that we're distincting, but book-order is a
  single simple thing for the specification's purposes. Parsing etc are not in-scope."
- **[TYPED]** on assay: "Assay is in-scope; change it commensurately. Assay is just for us, and
  the division of labor is mostly to give Opus something safe to work on *outside* the specs/
  tree; but it's still supposed to be a tightly-coupled, one-to-one pairing with our body of
  specwork, and should match."
- **[TYPED]** on who owns the order that the engine reads: "*For now*, it's shell-order." And:
  "That, I suppose, means it's *temporarily* an engine-axiom, to become owned-speech whenever
  we, well, design speech that *can say that*. Yes?" **[CONDUCTOR]**, put and not answered: the
  engine's reading of sh control flow stays the engine's for good; what later speech would own
  is each tightening above it, which removes a possible order and is therefore a closure.
- **[TYPED]** "Non-deterministic shell-looping-order *should* be in-scope, though, I think?"
  **[CONDUCTOR]**, put: it is in by construction once runtime order is in the fences, since the
  index fixes neither how often a site executes nor which iteration comes when.
- **[TYPED]**, of the engine's order: "nack on the wording `above`". A bare `before` does not parse:
  Alloy 6 reserves it. **[TYPED]** on `sitesBefore`, `executionsBefore`, and `mayExecuteBefore`:
  "Sure, ack. Honestly, there's some latitude there; aim for idiomatic and clear Alloy and
  understandable spec".
- **[TYPED]** on the opaque-review gate: "no opaque-review, nothing under spec for any of the
  identity-arc will touch opaque-review territory in my estimation. I will dispatch it if I feel
  it is needed."
- **[TYPED]** on what follows this arc: a sibling conductor is "waiting on you to complete your
  work to purse *another* invasive refactor; this time to raise the "isTrue" to a richer ternary
  that can express "unknowable" results and encode flag-dependant results over non-collapsed
  truth-bodies".

### § 5.2-the-edits

- "(AI doc) Say when an index signature beats var: named points compared, not a behaviour": the
  `using-alloy` skill's ban on the pre-6 idiom is now a ban on modelling a behaviour that way.
- "(AI dsn new) Register the three mechanisms the identity model leaves out" and "(AI dsn)
  Register order that only an author could tighten": `plans/317`.
- "(AI re dsn tool) Call the harness's unit an MSite, with book order beside runtime order":
  assay emits `sig MSite`, `site_<n>`, and `every_site`; the shared half and both identity
  documents follow in fences and prose. Checked: both documents parse, and the tooling crate's
  tests pass. No solver run and no completion gate followed it.
- "(- AI doc) Follow the MSite rename where the assay note and the praxis name the harness's
  unit": `notes/30Y`, `plans/30Z`.

### § 5.3-what-is-left-line-shaped-in-the-fences

**[CONDUCTOR]**, put to the human as the remaining mechanization and not objected to.

- The engine's order is still the book's: `sparedBy`, `staleAt`, and the untouched-route law read
  `above`. In a loop a command below a fact's MSite runs before it on the second pass.
- `World.siteWrites` holds one set of writes for an MSite and not one for each MExecution. A true
  completion record then reads as false on a later pass of a loop that re-points the entry's
  MKey.
- The premise `eachSiteExecutesAtMostOnceInBookOrder` joins the two orders and keeps loops out.
- An MSite that does not execute has no instant, so the persistence law says nothing where a
  command is elided.
