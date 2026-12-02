# 316da — Resolutions through state: a crosscheck (Fable, reviewer n)

> AI-authored (Fable 5.2, one reviewer of a panel, 2026-12-01, no human present). Notes-tier. A
> review of one change to `specs/311-identity.assay.md` (cited as `311`) and
> `specs/311w-identity.tests.assay.md` (cited as `311w`): the range `ai/main...HEAD` of
> `ai/r31-identity-resolution-as-state`. Nothing under `specs/` was edited and nothing was
> committed. Nothing here is ruled, and no line here is the human's.
>
> Grades: +SURE / ~SUSPECT / -GUESS / --WONDER. Each finding says whether it bears on
> *correctness* or on *value*, and whether it speaks *for* or *against* the change. "Witness" means
> a world the solver built for this review; "the specification's own book" means a pinned world
> that `311w` already holds. Every solver result below is AI-run, on Windows, with the jar's own
> glucose, one run, under a 300 s cap, at five atoms or fewer: evidence about that scope, never a
> proof. The commands are in § 7 in full, so that each result can be asked again.
>
> Order of work, as the brief set it: the materials were read; § 2 was set down with no tool; only
> then was the solver used. No subagent was used.

## § 1-judgement

- Correctness. The change is the right kind of move, and I ~SUSPECT it is sound by contract. It
  stops one false saying that I can show with a witness (§ 3,
  `fnd-the-old-test-kept-a-fact-whose-name-had-moved`), and it turns a held hole into a statement
  that one party signs. I found no counterexample to any of its laws. Its main law has a definite
  result only at eleven statements, and the locks beside the specification do not describe this
  text, so the evidence is thinner than the prose around it reads.
- Value. As built, the change is a floor and no product tier. The sparing tier is close to empty
  outside a flat key space, for a reason that is narrower than the ledger's wording: a store whose
  MResolution marks the store dies under any write inside the store (§ 4, with a check). Against
  the design it replaced, the change gives up one thing that was sound (keeping an unvouched name
  past a command that writes nothing) and gains one thing that no speech could reach before
  (sparing a sibling in one store). The flagship morning of `USER_STORY.md` stage 5 was out of
  reach before and is out of reach now; what blocks it changed from a rule of the engine to a
  missing statement.
- What I would do next, in order: `alt-a-site-that-writes-nothing-invalidates-nothing` (§ 5,
  checked at small scope); a ruling on whether a write inside a store touches the store's own
  MResolution (the question `311w:2.6.3` already cites); then the bookkeeping of § 3.

## § 2-the-first-judgement-before-any-solve

Set down from the reading alone. Each line is followed by what the solver then showed.

- `pre-a-root-key-had-a-free-pass` — the three rules never made stale an MKey scoped in an MWorld.
  *Held*: § 3, first finding.
- `pre-a-self-marked-store-dies-under-a-member-write` — the walk answers UNKNOWN for a member
  against its container, each ancestor needs a surviving MResolution, so an ancestor that marks
  itself is disturbed by any write beneath it. *Held*: § 4, first finding.
- `pre-sibling-sparing-needs-more-statements-than-any-law-is-asked-at` — *wrong*. A world that
  spares a sibling holds thirteen statements, and the second sparing command is asked at
  seventeen.
- `pre-the-old-test-spared-past-a-site-that-writes-nothing` — *held*: § 4, third finding.
- `pre-the-tables-changed-no-meaning` — *held at scope*: § 3.
- One probe of mine was vacuous on its first run: it asked that two MKeys have "one MParent, an
  MKey" with `in`, which an empty MParent satisfies. The solver returned a world with no store. The
  probe was tightened to `some … & MKey` and run again; § 7 holds the tightened form only.

## § 3-findings-on-correctness

### § 3.1-for-the-change

- **`fnd-the-old-test-kept-a-fact-whose-name-had-moved`** (+SURE, witness; correctness; for).
  The three rules of `ai/main` were written into the probe module beside the new definitions, so
  that one world answers both. The solver built this world at four atoms and eleven statements:
  two MKeys A and B of one MScheme, both scoped in one MRootWorld, with `:guarantees-unique-name`;
  the MResolution of B marks A; B MRefers to nothing at the probe; an MSite may-writes A and writes
  A's MReferent; from that MExecution on, B MRefers to a thing. Every statement in force is true
  at the probe, and each premise of `law_unstale_key_refers_as_at_the_probe` holds. The old rules
  do not make B stale and the old test spares a fact that reads B. The new definitions make B
  stale and do not spare the fact. This is the shape of `311w:3.3.3` (a name looked up through a
  thing that the command writes), with a move in it.
  Rests on: `invalidatedBy` and `readsThrough` in `311:3.3` and `311:2.6`.
- **`fnd-the-held-hole-became-a-statement-that-one-party-signs`** (~SUSPECT; correctness; for).
  On `ai/main` the persistence law was asked outside
  `hole_a_key_moves_and_the_site_writes_nothing_its_lookups_name`: the worlds where the old rules
  were wrong were removed from the question. Now those worlds are inside the law, and a wrong
  answer there has a false vouch behind it (`isTrue[f: VouchedFact, i]`: the answer depended on
  nothing outside what the marked reads MRefer to). That is what `311:0` asks of a wrong answer.
  The ~SUSPECT is for the one premise that the next section discusses.
- **`fnd-a-dead-name-read-through-kills-its-reader`** (+SURE by reading; the specification's own
  book `311w:3.3.3`; correctness; for). `dependencyFacts` closes a fact over each MResolution of
  each level of each marked read, so the two gaps that `316b` § 8.1 names for the earlier build
  are closed by the one definition, and no second test exists to drift from the first.
- **`fnd-the-tables-did-not-move-a-meaning`** (+SURE at scope, by a check and by reading;
  correctness; for). The writeset, both readings of the exclusion, and the answer for a member
  were written again in the untabulated form of `ai/main` and asked against the committed
  definitions for every MSite and every pair of MKeys: no counterexample at four atoms and nine
  statements, with a twin that demands a spread beyond the seed, two readings that differ, and an
  entry given whole. By reading, each table is the set of the answers of a total function, read
  back on the same arguments. I looked for an argument swapped in `entryAnswer` and
  `memberAnswer` (the region test takes the entry first) and found none.
- **`fnd-nothing-in-the-engines-definitions-reads-the-world`** (+SURE by reading; correctness;
  for). `survivesBy`, `undisturbedBy`, `invalidatedBy`, and `readsThrough` read marked reads and
  statements in force. `dependsOn` is read only by `isTrue`, `survivalIsSound`, and the premise.

### § 3.2-against-the-change-or-open

- **`fnd-the-persistence-law-is-measured-thinly`** (+SURE of what is measured; correctness;
  against the evidence, not the design). `law_unstale_key_refers_as_at_the_probe` at thirteen
  statements has no result on this text (`316a` § 15.4); the result that exists is five atoms and
  eleven statements. I asked the law at four atoms and thirteen statements: no counterexample in
  105 s. That adds little. At four atoms the law's own twin has no world, a weaker twin (a name
  with a store above it, not stale past a command that writes a declared entry) has no world, and
  only a flat twin has one. So the four-atom result speaks of flat worlds of two MKeys.
- **`fnd-the-locks-beside-the-specification-describe-another-text`** (+SURE; correctness of the
  record; against). `git diff ai/main...HEAD -- specs/` changes the two documents and neither
  lock. `311-identity.lock.json` still holds rows for `law_unstale_route_is_untouched` and its
  twins, which this text does not contain, and no row for
  `law_a_surviving_resolution_is_unaffected`. The sentence of `311` that the results of every
  command are in the lock beside it is untrue of this branch. No result of this build has been
  accepted by the act that `30Z:lock-is-the-ratchet` names.
- **`fnd-the-movement-premise-is-no-foundation-that-the-document-lists`** (~SUSPECT; correctness,
  attribution; against as written, not as meant). I ran the specification's own
  `kill_unstale_key_refers_as_at_the_probe_by_a_move_that_no_write_accounts_for`: satisfiable in
  21 s. In the world returned, no MExecution writes, each MResolution depended on nothing, every
  statement in force is true, and a name that is not stale has moved. So the law stands on
  `everyKeyMovesOnlyWhereAWriteAffectsWhatItsResolutionsDependedOn` alone there. `311:0.1` lists
  three kinds of foundation, and this premise is none of them; the commentary of `311:3.6` says so
  ("no party's statement and no axiom about sh"). My reading: the premise does two jobs. It
  defines `dependsOn` for a MResolution (what a name's reference rests on is what must be written
  for the name to move), and it carries the ruled horizon
  `314a:rul-host-state-changes-only-at-book-actions`. Under that reading a move with a true vouch
  and no write is outside churn, which is ours and attributed to nobody, and a move by a write to
  something unmarked is a false vouch. That is coherent. It is not what the normative text says,
  and a later reader can take the premise for a thing a test discharges.
- **`fnd-an-unvouched-name-is-no-longer-held-still-by-the-ruling`** (+SURE by reading;
  correctness and value; against). The premise applies only where every level behind the MKey has
  a MResolution. So for a name with an unvouched level the model now admits a move at an
  MExecution that writes nothing, and answers by making that name stale after every MSite. The
  build of `316b` § 6 had "no MKey moves at an MExecution that writes nothing" as a premise for
  every MKey. Dropping it is safe. It is also why the loss of § 4, third finding, is not forced.
- **`fnd-the-catalog-of-a-looked-up-name-is-no-level`** (~SUSPECT, witness; correctness, defence
  in depth; against). `levelsOf` holds a name's yields and the MKeys above its *identity*. The
  MParent-Catalog of a natural MKey is neither. Witness, five atoms and twelve statements: a
  natural MKey N that the MVantage scoped in its ambient instance C; N yields Q; the MResolution of
  N marks Q and that of Q marks Q; C has no MResolution; an MSite that writes nothing may execute
  before. C is stale and N is not. The engine itself placed N in C, and its own axiom
  (`shellResolvesInTheAmbientInstance`) says that N MRefers to what a route through C's MReferent
  passes to. On `ai/main` the routing rule read that MParent, given whole, unless a closing act
  said otherwise. Now only the vouch covers it, and the party who vouches (the MScheme's owner) is
  not the party who chose the instance. No law is broken: a vouch that omits the catalog is false
  where the catalog matters. The question for the sitting is whether a dependence that the engine
  knows by its own construction should be left to a signature.
- **`fnd-the-attribution-block-names-no-resolution-a-survival-read-through`** (+SURE by reading;
  correctness, attribution; against, and cheap). `311:3.5.1` lists what every survival names: the
  store warrants, the name warrants, the route closures, the closed may-read sets. It does not
  list the MResolutions that the surviving fact read through, and `311:3.5` has no support
  function for a survival. After this change a false MResolution of one MScheme's owner
  under-executes another author's line, which is the case `IMPLEMENTATION.md` ranks worst when
  unattributed. The fences make the repair easy: `dependencyFacts[f]` is that support.
- **`fnd-the-register-and-the-indexes-still-describe-the-design-before`** (+SURE of § 5 by
  reading, which `316b` § 9.3 already admits; ~SUSPECT that an entry is owed in `311:4.2`;
  correctness of the record; against). `311:5.2` still files the traversal's closing act and a
  command's read-set closure under invalidation with the flag column "no", and has no row for the
  vouch over a MResolution's marked reads, which is the new knife. `311:4.2` has no entry against
  the passage of `USER_STORY.md` stage 5 that a fact's read side needs "nothing new to author":
  after this change a sparing needs a MResolution for each level of each read MKey.
- **`wnd-a-name-with-an-unknown-chain-is-not-top`** (--WONDER; outside the change; correctness).
  Two worlds that the solver returned used a read MKey with no MParent at all. `readsetMemberIsTop`
  makes a member ⊤ where its chain ends at the MRoute, and not where the chain ends at an unknown
  link. After the change such a name is fully vouched by one MResolution. I did not find a wrong
  answer through it; the hole `hole_two_separated_things_reach_one_thing_beneath` removes the one
  I tried to build by hand.

## § 4-findings-on-value

- **`fnd-a-store-that-marks-itself-dies-under-any-write-inside-it`** (+SURE at scope: a check, its
  twin, and two runs with no world; value; against the build as its books use it). The books of
  `311w` vouch a name by marking the name itself (`316b:rdg-a-root-level-id-marks-itself`). For a
  leaf that works. For a container it cannot: `compare()` never answers DISJOINT for a member
  against an MKey above it (no world at five atoms and ten statements, with no entry given whole,
  no MCorrespondence, and no composite MKey), so an MSite that may-write a member disturbs every
  vouched fact that marks an MKey above that member (no counterexample at the same scope; the twin
  has a world). A fact about a thing in a store reads through the MResolution of the store. So:
  no world at five atoms and fourteen statements spares a fact past a write to its sibling while
  the store's MResolution marks the store. The same holds one level up at each level, to the
  root: where the root's MResolution marks the root, any write to anything beneath it invalidates
  every MKey beneath it. `311w:2.6.3` (stage five, the list file named) therefore stays unspared
  if Tessa and the stdlib vouch every level in the way the sparing books do. `316b` § 7.1 names
  the effect (`loss-nothing-survives-beneath-a-described-parent`) for the earlier build; this is
  the mechanism in this build, and it is the question that `311w:2.6.3` already cites as
  `312d:sus-a-contained-write-touches-its-store`, now deciding every chain and not one book.
- **`fnd-a-sibling-is-spared-once-the-store-is-vouched-to-rest-on-a-member`** (+SURE, witness;
  value; for). Witness, five atoms, thirteen statements in force: a store P scoped in an MRootWorld
  and two members R and M of one shape with `:guarantees-unique-name`; a verdict fact reads R; an
  MSite may-writes M and writes M's MReferent; the MResolution of R marks R, and the MResolution of
  P marks R. The fact is spared. The old test has no such world at the same scope (five atoms,
  fourteen statements): its token rule compared each write with each MKey above the read name, and
  no statement could turn that off. So the change moves "nothing survives a write to a sibling"
  from a rule of the engine to a default that speech removes. The speech that removes it is
  narrow: the store's name must be said to rest on something that the write is DISJOINT from, a
  member or a thing elsewhere. Read as ops, that is often true (a volume group's name is held in a
  label on one member; a filesystem's identifier in its superblock). The usual honest answer,
  "the name is held in a table that the parent keeps", marks the parent and dies as the finding
  above says. Value recovery therefore needs the entry in the parent's table to be a thing with
  an MKey of its own (`312cg:hold-catalog-entries-as-referents`), or a ruling that a write to a
  member does not write the store's own name.
- **`fnd-a-command-that-writes-nothing-now-invalidates-every-unvouched-name`** (+SURE: the
  specification's own book, a probe on that book, and a free witness; value; against, measured
  against the design before). `311w:2.6.6` pins it on purpose: a `describe-volumes` with a closed,
  empty at-most set invalidates the read id, and the fact is spared past neither MSite. Asked of
  that same book, the old test spares the fact past both MSites, in a world where no MKey moves
  and no write affects what the fact depended on. A free witness at four atoms shows the same
  with five statements in force. For the admin this is the stage of `USER_STORY.md` where an
  assignment, a `set -eu`, or a guard's own check stands above the lines that Dorc removes: with
  the flag set, each of those commands now turns every line beneath it into a guard unless every
  level of every read name is vouched. Under the ruling that host state changes only at a book's
  actions, the old answer there was not unsound. This is the one loss in the change that I judge
  unforced; § 5 holds the alternative.
- **`fnd-without-the-flag-no-name-outlives-any-command`** (+SURE by reading and by the
  specification's own book `311w:2.6.7`; value; against in the unflagged stages, neutral in the
  flagged). `flagged` is a conjunct of `survivesBy`, and `invalidatedBy` reads survival, so with
  the flag off every MKey is stale at every MSite that some MSite may execute before. On `ai/main`
  a fact was already spared past no MSite without the flag, so no elision is lost by the letter.
  What is new is that identity is lost too: `compareAt` answers UNKNOWN there, and the sentence of
  `311:4.2` that every SAME generator but the sentinel is vouch-tier and unflagged no longer
  describes any MSite but the first. The gap between `311` and the unflagged renders of the
  README (lines removed beneath `set -eu` and an assignment, `316b` § 8.2) now has two locks on
  it: the flag, and a MResolution at every level.
- **`fnd-the-flagship-morning-was-out-of-reach-before-and-is-out-of-reach-now`** (+SURE by the
  specification's own books `311w:2.6.2` to `2.6.4`; value; neither for nor against). On
  `ai/main` the index given whole read KNOWN_UNSPOKEN against the status file, and the list file
  named made the status file's name stale by the token rule. Now the first is unchanged and the
  second is stale because nobody vouched a level. The change loses no render that the model could
  reach; it changes the blocker from one that no author could remove to one that names who has
  not spoken.
- **`fnd-every-refusal-to-spare-now-names-a-missing-or-a-disturbed-fact`** (~SUSPECT; value, the
  aid product; for). Each case of `invalidatedBy` is an object: a level with no MResolution, whose
  MScheme has one owner, or a MResolution that one MSite's writeset disturbed. The token rule had
  no such object to show. For "why is this line still here", that is a better answer than the
  design before could give, and it points at the party who can repair it.
- **`fnd-the-new-knife-sits-with-scheme-owners-and-cuts-other-authors-lines`** (~SUSPECT; value,
  who pays; against in burden, in keeping with the fence). The admin types nothing new. A tool
  author who reads names of the stdlib's MSchemes writes nothing new, and gets nothing until every
  owner above has vouched. An author who mints an MScheme (the `org.foob.Certs` of
  `USER_STORY.md` stage 4) must now say, per shape, what could re-point a name, or stay at
  guards; an identity `resolve()` that reads nothing marks nothing and is ⊤. The stdlib carries
  the most: each MScheme on each chain, and a root whose MResolution outlives every write on the
  host. The knife is of the class that the bought-unsoundness section already fences (clean,
  finished speech that is wrong; under the flag; attributed), provided the attribution finding of
  § 3.2 is repaired.
- **`fnd-two-statements-now-describe-one-lookup`** (~SUSPECT; value, authoring effort; against).
  The emitted MTraversal with its closing act (containment, read by the region test only) and the
  marked reads of the MResolution (dependence) are both the lookup owner's, about one lookup, and
  usually name the same MKeys. `316b` § 8.4 holds this as the largest departure. It falls on few
  authors, and it is a place where the two will drift.

## § 5-against-the-design-it-replaced-and-against-something-better

- Against the three rules, in one line each. The rules were unsound at a root (§ 3.1, first
  finding). They withdrew too much inside a store with no speech that could repair it (§ 4,
  second finding). They kept an unvouched name past a command that writes nothing (§ 4, third
  finding), which the change gives up. Their law was asked outside a hole that removed the cases
  in doubt. On correctness the change is better; on value it is lower by default and higher in
  what speech can reach.
- **`alt-a-site-that-writes-nothing-invalidates-nothing`** (~SUSPECT sound; checked at small
  scope; value; a better form of the same design). Let an MSite invalidate an MKey only where the
  MSite's writeset alone is ⊤ or has a member, and add the premise that no MKey moves at an
  MExecution that writes nothing. Asked as the persistence law with that weaker staleness: no
  counterexample at four atoms and eight statements, and none at five atoms and nine statements
  (122 s of search, the scope at which `316a` § 15.5 prices the built law at 118 s). The twin has
  a world in which a name is stale as built and not stale under this form. Without the added
  premise the check dies (a world in 5 s), so it rests on
  `314a:rul-host-state-changes-only-at-book-actions` and on the completion record. It costs no
  speech and restores the third finding of § 4. It leaves one question to the human: an empty,
  closed at-most set is still an author's at-most claim, so whether a name may outlive such an
  MSite without the flag is the flag's question (`316b` § 8.2), and this form does not answer it.
- **`alt-a-write-says-whether-it-writes-content-or-the-name`** (-GUESS; no witness; value; a
  direction). `311:3.3` notes that a may-write entry carries no mutator species. The first two
  findings of § 4 say what that costs: a write to a member's content and a re-keying of the store
  look alike to `compare()`, so the store's MResolution must be defended against both. If an entry
  could say that it writes what a name MRefers to and not which thing the name MRefers to, a
  default MResolution for each level ("re-pointed only by a write to this name or a lifecycle write
  above it") would need no speech from the store's owner, and would be the three species of the
  design before, expressed as state. It trusts the verb's author with one more distinction. I did
  not model it.
- A question I leave open: whether the MParent-Catalog of a natural MKey should be among the
  levels that `invalidatedBy` requires (§ 3.2). It is more defensive and it costs every looked-up
  name one more MResolution.

## § 6-looked-for-and-not-found

- A counterexample to `law_unstale_key_refers_as_at_the_probe`, to `law_sparing_is_sound`, or to
  `law_a_surviving_resolution_is_unaffected`: none found. I did not ask any of them at a scope
  beyond what `316a` § 15.4 reports, but for the four-atom run of § 3.2.
- A meaning changed by the re-encoding for speed: none found, by reading and by the check of § 3.1.
- A bound lowered to make a command finish: none. The two changed bounds are raised (ten to
  twelve statements, fourteen to seventeen), and the eleven-statement persistence command stands
  beside the thirteen-statement one.
- An engine definition that reads the world stratum: none.
- A sparing that a true statement of *another* author removes (the monotonicity of
  `USER_STORY.md` stage 2): none found by reading. A second MResolution for one MKey can
  invalidate it (`316b:rdg-every-resolution-of-a-level-must-survive`), and both are one owner's.
  I did not ask the solver; the property is about two worlds.
- A reason that the narrowed hole (`hole_a_site_writes_through_a_key_that_has_moved`, at-most
  entries only) is too narrow: none found. The argument rests on `holds`, `owns`, `affects`,
  `passes`, and `dependsOn` being timeless, which the unacked reading of `311:3.6` states.
- Not looked for: the ring of two MResolutions across two speakers (`316b` § 7.3), cells, the
  region law's accepted counterexample, the composite hole, and anything under the quarantine
  directory.

## § 7-the-probes

One module that opens `species` of the compiled `311w`. The first block is the three rules and the
sparing test of `ai/main`, transcribed by hand from `git show ai/main:specs/311-identity.assay.md`
with each name prefixed `old`; the transcription is mine and is a place an error could sit.

```
pred oldHasTraversalMembers[k: MKey] {
   (some l: levelsOf[k] | some crossed[l] or (not traversalClosed[l] and some l.mParent & MKey))
   or some (RecordsLookedUpIn & InForce & placedKey.k).inKey
}
pred oldTouchesTraversal[w: MKey, k: MKey] {
   (some l: levelsOf[k] |
      (some m: crossed[l] | tabledCompare[w, m] != DISJOINT)
      or (not traversalClosed[l] and some p: l.mParent & MKey | regionTest[p, w] != DISJOINT))
   or some g: (RecordsLookedUpIn & InForce & placedKey.k).inKey | tabledCompare[w, g] != DISJOINT
}
pred oldRoutingInvalidatedBy[l: MSite, k: MKey] {
   (siteWritesetIsTop[l] and oldHasTraversalMembers[k])
   or (some w: siteWriteset[l] | oldTouchesTraversal[w, k])
   or ((siteWritesetIsTop[l] or some siteWriteset[l]) and some (levelsOf[k] + k).scheme & Engine.lookupReadSetOpen)
}
pred oldTokenInvalidatedBy[l: MSite, k: MKey] {
   (siteWritesetIsTop[l] and some identity[k].^mParent & MKey)
   or (some w: siteWriteset[l], p: identity[k].^mParent & MKey | tabledCompare[w, p] != DISJOINT)
}
pred oldLifecycleInvalidatedBy[l: MSite, k: MKey] {
   (siteWritesetIsTop[l] and some w: identity[k].^mParent & MKey | some w.mParent & MRootWorld)
   or (some w: siteWriteset[l] | some w.mParent & MRootWorld and w in identity[k].^mParent)
}
pred oldStaleAt[s: MSite, k: MKey] {
   some l: sitesThatMayExecuteBefore[s] |
      oldRoutingInvalidatedBy[l, k] or oldTokenInvalidatedBy[l, k] or oldLifecycleInvalidatedBy[l, k]
}
pred oldSpared[l: MSite, f: VerdictFact] {
   flagged
   l in sitesThatMayExecuteBefore[f.atSite]
   not readsetIsTop[f]
   no r: readset[f] | oldStaleAt[f.atSite, r]
   all r: readset[f] {
      not writesetIsTop[l, writesetsAgainst[l][r]]
      all w: writesetsAgainst[l][r] | memberAnswer[l, w, r] = DISJOINT
   }
}
```

The commands. `P` below stands for the six premises of the persistence law and
`outsideThePersistenceHoles`, written out as in `311:3.6`; `S[i]` stands for
`axiomaticByContract[i] and axiomaticByDifferentialTest[i] and noStoreIsAmongItsOwnContents`;
`plain` stands for `no GivenWhole and no DeclaresCorresponds & InForce and no CompositeKey`.

```
check a_marked_container_is_disturbed_by_a_write_to_a_member {
   plain implies all l: MSite, g: VouchedFact, m: atMostEntries[l], p: g.markedReads |
      p in identity[m].^mParent implies l -> g not in undisturbed
} for 5 but 4 Int, 10 Claim

run a_marked_container_is_disturbed_by_a_write_to_a_member_premise {
   plain
   some l: MSite, g: ResolutionFact & InForce, m: atMostEntries[l], p: g.markedReads |
      p in identity[m].^mParent and g.resolutionOf = p and atMostClosed[l] and entailmentFinished[m]
         and not readsetIsTop[g] and knownChain[identity[m]]
} for 5 but 4 Int, 10 Claim

run a_container_never_reads_disjoint_from_a_member_without_another_derivation {
   plain
   some m, p: MKey | p in identity[m].^mParent and tabledCompare[m, p] = DISJOINT
} for 5 but 4 Int, 10 Claim

run a_fact_is_spared_past_a_write_to_its_sibling_in_one_store {
   some i: Instant {
      S[i] and outsideTheSparingHoles[i] and plain
      some e: executionAfter[i], f: VerdictFact & InForce, m: atMostEntries[e.ofSite], r: readset[f] |
         spared[e.ofSite, f] and some e.writes and some f.dependsOn
            and some identity[m] and some identity[r] and identity[m] != identity[r]
            and identity[m].mParent = identity[r].mParent and some identity[m].mParent & MKey
            and m.mRefersTo[i] in e.writes and some m.mRefersTo[i]
   }
} for 5 but 4 Int, 14 Claim

run a_fact_is_spared_past_a_sibling_write_and_the_store_marks_itself {
   -- the run above, less its last line, and:
   --    some p: identity[r].mParent & MKey | p in resolutionFacts[p].markedReads
} for 5 but 4 Int, 14 Claim

run the_old_test_spares_a_fact_past_a_write_to_its_sibling_in_one_store {
   some i: Instant {
      S[i] and plain
      some e: executionAfter[i], f: VerdictFact & InForce, m: atMostEntries[e.ofSite], r: readset[f] |
         oldSpared[e.ofSite, f]
            and some identity[m] and some identity[r] and identity[m] != identity[r]
            and identity[m].mParent = identity[r].mParent and some identity[m].mParent & MKey
   }
} for 5 but 4 Int, 14 Claim

run the_old_test_spares_a_fact_whose_read_key_has_moved {
   P
   some e: MExecution, f: VerdictFact & InForce, r: readset[f] |
      f.atSite in arrivedAt[e] and no ofSite.(f.atSite)
         and (all l: sitesThatMayExecuteBefore[f.atSite] | oldSpared[l, f])
         and e.ofSite in sitesThatMayExecuteBefore[f.atSite]
         and not oldStaleAt[f.atSite, r]
         and r.mRefersTo[e] != r.mRefersTo[ProbeInstant]
         and everyLevelBehindIsVouched[r]
         and staleAt[f.atSite, r] and not spared[e.ofSite, f]
} for 4 but 4 Int, 11 Claim

run the_old_test_spares_past_a_site_that_writes_nothing_and_the_new_test_does_not {
   P
   all e: MExecution | no movedAcross[e]
   some l: MSite, f: VerdictFact & InForce |
      atMostClosed[l] and no atMostEntries[l] and some ofSite.l and no (ofSite.l).writes
         and MExecution in ofSite.l
         and oldSpared[l, f] and not spared[l, f] and l -> f in undisturbed
         and some f.dependsOn and f.dependsOn in f.markedReads.mRefersTo[ProbeInstant]
} for 4 but 4 Int, 8 Claim

-- in a module that also opens the compiled book of 311w:2.6.6, at that book's own scope:
run the_old_test_spares_the_unvouched_id_past_both_sites_and_the_new_test_past_neither {
   (all i: Instant | axiomaticByContract[i] and axiomaticByDifferentialTest[i])
   let f = atSite.site_3 |
      oldSpared[site_1, f] and oldSpared[site_2, f] and not spared[site_1, f] and not spared[site_2, f]
         and no (MExecution.writes).*affects & f.dependsOn
         and (all e: MExecution | no movedAcross[e])
}

run an_unstale_natural_key_whose_catalog_is_stale {
   flagged
   some s: MSite, n: MKey |
      isNaturalKey[n] and some n.mParent & MKey and staleAt[s, n.mParent] and not staleAt[s, n]
         and some sitesThatMayExecuteBefore[s] and some identity[n]
} for 5 but 4 Int, 12 Claim

pred altInvalidatedBy[l: MSite, k: MKey] {
   (siteWritesetIsTop[l] or some siteWriteset[l]) and invalidatedBy[l, k]
}
pred altStaleAt[s: MSite, k: MKey] { some l: sitesThatMayExecuteBefore[s] | altInvalidatedBy[l, k] }
pred noKeyMovesWhereNothingIsWritten { all e: MExecution | no e.writes implies no movedAcross[e] }

check alt_a_key_not_stale_past_sites_that_write_refers_as_at_the_probe {
   P and noKeyMovesWhereNothingIsWritten implies
      all i: Instant, s: arrivedAt[i], k: MKey | not altStaleAt[s, k] implies
         k.mRefersTo[i] = k.mRefersTo[ProbeInstant]
} for 4 but 4 Int, 8 Claim
-- asked again as alt_at_five_atoms_and_nine_statements, for 5 but 4 Int, 9 Claim

run alt_a_key_not_stale_past_sites_that_write_refers_as_at_the_probe_premise {
   P and noKeyMovesWhereNothingIsWritten
   some i: Instant, s: arrivedAt[i], k: MKey | not altStaleAt[s, k] and staleAt[s, k] and some k.mRefersTo[i]
      and some executedBy[i] and (some e: MExecution | some e.writes and some movedAcross[e])
} for 4 but 4 Int, 8 Claim

run alt_dies_without_the_ruling_that_nothing_moves_where_nothing_is_written {
   P and not noKeyMovesWhereNothingIsWritten
   some i: Instant, s: arrivedAt[i], k: MKey | not altStaleAt[s, k] and k.mRefersTo[i] != k.mRefersTo[ProbeInstant]
} for 4 but 4 Int, 8 Claim
```

Three more, not written out: the persistence law and its twin exactly as in `311:3.6`, at
`for 4 but 4 Int, 13 Claim`, with a weaker twin (the twin less its moved MKey, and with a declared
entry at the writing MSite) and a flat twin (the twin less the MKey above the identity); and the
check of the tables, which defines the writeset against a read MKey, the writeset with every
container contributing, and the writeset at the test in the comprehension forms of `ai/main` (with
`regionTest` and `compare` in place of the tabled functions) and asks equality with the committed
`writesetAgainst`, `writesetUnexcluded`, `writesetAtTest`, `writesetsAgainst`, `writesetsAtTest`,
and `memberAnswer`, for every MSite and pair of MKeys, at `for 4 but 4 Int, 9 Claim`.

| command | scope | result | translation, search |
| --- | --- | --- | --- |
| `a_marked_container_is_disturbed_by_a_write_to_a_member` | 5, 10 statements | no counterexample | 15 s, 0.3 s |
| its `_premise` | 5, 10 | a world (none at 8 statements) | 1 s |
| `a_container_never_reads_disjoint_from_a_member_without_another_derivation` | 5, 10 | no world | 6 s, 0.4 s |
| `a_fact_is_spared_past_a_write_to_its_sibling_in_one_store` | 5, 14 | a world, 13 statements in force | 23 s, 1.2 s |
| `a_fact_is_spared_past_a_sibling_write_and_the_store_marks_itself` | 5, 14 | no world | 23 s, 1.1 s |
| `the_old_test_spares_a_fact_past_a_write_to_its_sibling_in_one_store` | 5, 14 | no world | 269 s, 1.4 s |
| `the_old_test_spares_a_fact_whose_read_key_has_moved` | 4, 11 | a world | 48 s, 0.1 s |
| `the_old_test_spares_past_a_site_that_writes_nothing_and_the_new_test_does_not` | 4, 8 | a world | 31 s, 0.02 s |
| `the_old_test_spares_the_unvouched_id_past_both_sites_and_the_new_test_past_neither` | the book's | a world | 3 s |
| `an_unstale_natural_key_whose_catalog_is_stale` | 5, 12 | a world | 18 s, 0.2 s |
| `alt_a_key_not_stale_past_sites_that_write_refers_as_at_the_probe` | 4, 8 | no counterexample | 5 s, 6.5 s |
| its `_premise` | 4, 8 | a world | 5 s |
| `alt_at_five_atoms_and_nine_statements` | 5, 9 | no counterexample | 18 s, 122 s |
| `alt_dies_without_the_ruling_that_nothing_moves_where_nothing_is_written` | 4, 8 | a world | 5 s |
| the persistence law of `311:3.6` | 4, 13 | no counterexample | 7 s, 105 s |
| its twin as written; the weaker twin | 4, 13 | no world; no world | 7 s, 3 s; 6 s, 1 s |
| its flat twin | 4, 13 | a world | 7 s, 1 s |
| the tables against the forms of `ai/main` | 4, 9 | no counterexample | 20 s, 1.8 s |
| its twin | 4, 9 | a world | 3 s |
| `311w`'s `kill_unstale_key_refers_as_at_the_probe_by_a_move_that_no_write_accounts_for` | 5, 13 | a world | 21 s, 0.1 s |
