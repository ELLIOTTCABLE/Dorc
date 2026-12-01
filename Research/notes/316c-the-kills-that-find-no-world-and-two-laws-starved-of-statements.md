# 316c — The kills that find no world, and two laws starved of statements: a ledger

> AI-authored (Fable 5.2, 2026-12-01, the human away and working with sibling conductors).
> Notes-tier ledger of an autonomous diagnosis of the commands of `specs/311-identity.assay.md`
> and `specs/311w-identity.tests.assay.md` that the locks hold as other than green. Nothing in
> `specs/` was edited. **[TYPED]** is the human's own words, verbatim. **[CONDUCTOR]** is the
> conductor's and is acked by nobody. Every measurement is AI-run process evidence at small
> bounds, most of them one run on one workstation; "no counterexample" is a statement about the
> scope beside it. Grades: +SURE / ~SUSPECT / -GUESS / --WONDER. A probe below is a scratch
> command over the compiled modules, never committed; where a probe matters to a recommendation,
> its body is given in words so that a successor can rebuild it.

## § 1-the-remit

- **[TYPED]** "diagnose the poorly-behaved Alloy results that have no other home"; "attempt to
  narrow down specific root-cause and *correct*-within-the-design path forward for the red
  kills/meta-tests"; "Come to me with a (product-design-forward) diagnosis", and with how to
  bring the specification "to its best "supports the project in becoming better" state, for each
  one you choose to take on."
- **[TYPED]** "my suspicion is that a large part of your job here is going to be understanding
  subtleties where the design conflicted with itself across several eras".
- What the committed locks hold as other than green, at the tip this ledger starts from: in 311,
  the accepted counterexample of `law_exclusion_readings_agree` and a timeout of
  `law_disjoint_is_sound_at_unequal_depth`; in 311w, five kills that find no world, two kills that
  time out, and five error rows of the book `two_files_one_filesystem`.

## § 2-the-finding-above-the-kills-a-law-sees-six-statements

- `fnd-a-law-at-the-shared-scope-sees-six-statements` (+SURE of the mechanism, read from
  `specs/shared.assay.md` and `notes/30Y` § 2.2) — a statement is in force exactly when some MSite
  carries it, and every statement is an atom of assay's `Claim`. A law asked `for 6 but 4 Int`
  therefore considers worlds of at most six statements in force. Most worlds in which two authors'
  statements compose into an answer hold more than six. A premise twin proves that the law has
  some world, and it does not prove that the law has the worlds of its longer paths.
- The probe that follows from it: each law of 311 that runs at six statements, asked again at
  five atoms of every kind and twelve statements (`5 but 4 Int, 12 Claim`). Five atoms is a
  smaller world than six in every kind but statements, so the two scopes are not comparable, and
  a result at one says nothing about the other.

  | law | at `5 but 4 Int, 12 Claim` |
  | --- | --- |
  | `law_natural_same_is_sound` | no counterexample |
  | `law_natural_disjoint_is_sound` | no counterexample |
  | `law_same_is_sound` | no counterexample |
  | `law_disjoint_is_sound` | no counterexample |
  | `law_compare_same_is_sound` | no counterexample |
  | `law_compare_disjoint_is_sound` | no counterexample |
  | `law_region_disjoint_is_sound` | **counterexample** (§ 3) |
  | `law_unstale_route_is_untouched` (written at nine statements) | **counterexample** (§ 4) |

  Each ran in under three minutes on the workstation. The region law's counterexample was also
  returned by CI over the committed text of the law, with only its scope clause changed.
- Not swept: the two sparing commands (already at ten and fourteen statements), the persistence
  law (thirteen), the unequal-depth command (eleven), and the laws that read no world relation.

## § 3-the-region-law-is-false-at-twelve-statements

`311:2.9-the-traversal-and-the-region-test`, the first form of step 3.

- `fnd-a-closure-on-another-level-answers-for-the-leaf` (+SURE of the counterexample; the reading
  of it is the conductor's) — the first form asks that x has at least one MTraversal of D's MSort,
  on any level of x, and that every such MTraversal is closed, alias-closed, and DISJOINT from D.
  A closing act is true of the routes to the MReferent of the level that emitted it. So a closed
  MTraversal on the level above x says nothing of the routes to x's own MReferent, and the form
  reads DISJOINT while a route through D's MReferent passes to x's.
- The world, as the solver returned it and as a second probe pinned it: x is a natural MKey whose
  lookup emitted nothing; x is looked up in a store; D is a sibling of x's identity in that
  store, separated from it by `:guarantees-unique-name`; the store's own lookup emitted a closed
  MTraversal of D's MSort that does not hold D. Every statement in force is true. The region test
  reads DISJOINT for D and x, and D's MReferent passes to x's.
- In the words of ops: a path that an author described without emitting the directories it
  crosses, inside a filesystem whose own describer did emit and close the directories that the
  device path crosses. A directory written whole then reads DISJOINT from a file beneath it.
  The lazier lookup gets the stronger answer because a stranger was diligent, which inverts
  `311:2.9`'s own sentence that no emission is "the coarse, safe floor".
- A repair was probed and not applied: the existence clause of the first form asks for a closed
  MTraversal of D's MSort on a level of `x.*yielded` (the levels that MRefer to x's own
  MReferent, by the truth of `:yields`), and the rest of the form is as it is. With that one
  change, at `5 but 4 Int, 12 Claim`: the law has no counterexample, a twin that demands the
  first form alone is satisfiable, and the second form alone (the placing route) has no
  counterexample either.
- `fnd-the-alias-closure-never-bears` (+SURE at the scope asked) — with that repair, the law
  still has no counterexample at `5 but 4 Int, 12 Claim` when no `alias nothing-else` is
  premised true. Without the repair the same holds at `5 but 4 Int`. The reason by hand: the
  form already asks `compare()` = DISJOINT of each member against D, which is sound and already
  rests on `:guarantees-unique-name`, and the closing act's truth is about MReferents, so it
  already covers a route through an alias. This is why
  `kill_region_disjoint_is_sound_alias_nothing_else` finds no world at five or six atoms. On CI
  at twelve statements the kill is satisfiable, and only because the law itself is false there.
  It is the question that `311:6.3-open-names` holds open ("Whether licensing needs both ends in
  agreement, either end, or a lattice"), measured: the fences demand both ends, and the second
  end adds speech and no safety.

## § 4-the-untouched-route-law-is-false-at-twelve-statements

`311:3.3-invalidation-three-mutator-species`, with rule 3 of `311:2.6-may-write-the-writeset`.

- `fnd-a-finished-record-hides-what-a-whole-write-covers` (+SURE of the counterexample) — an MSite
  writes an entry given whole, P, and closes its at-most set. The completion record is true when
  the MExecution writes P's MReferent and what a route through it passes to. Rule 3 puts the
  MKeys beneath P in the writeset, except that where P's entailment is finished, the entailment's
  members stand in for them (`311:2.10-places-the-upward-lookup`). The finished record is true
  when nothing outside the entailment is affected, and `affects` is not `passes`. So with a
  finished record and an empty entailment, both true, the writeset holds P alone; the MExecution
  writes an MReferent beneath P; an MKey whose MTraversal crosses the MKey of that MReferent is
  not invalidated, since `compare()` reads P and that MKey DISJOINT as siblings.
- The counterexample survives a premise that excludes every world of § 3, so the two defects are
  two.
- The sparing test does not have this defect: it reads a whole write entry against a read MKey by
  the region test (`memberAnswer`), and P "stays an entry of that test". Invalidation reads every
  entry by `compare()` and relies on rule 3 alone for what P covers.
- This is one statement serving two rows of `311:5.1-by-what-is-true-in-the-world` (the footnote
  "One statement in two rows"): the finished record's truth sentence is the WRITE row's, and its
  use as the enumeration of P's members is the ROUTE row's, for which it has no truth sentence.
  `312e:fnd-the-finished-records-truth-never-bears` measured the same seam from the other side:
  where the record's truth is read, another closure already implies it; where the record is
  relied on, its truth is not what is relied on.
- `fnd-the-route-law-omits-the-composite-hole` (+SURE of the counterexample) — a second world
  breaks the law with no whole write in it: two composite MKeys that are SAME by their parts and
  MRefer to two MReferents, so that `compare()` reads a written MKey DISJOINT from an MTraversal
  member that MRefers to the written MReferent. That world is inside
  `hole_composite_keys_with_same_parts_refer_differently`, which the two laws of `compare()`
  exclude and this law's premise does not name.
- Probed and not applied, at `5 but 4 Int, 12 Claim`. With the composite hole excluded and
  nothing else changed, the law still has the counterexample of the first bullet. With the
  composite hole excluded and one more condition on the MSite (no whole write entry whose region
  test reads other than DISJOINT against a MTraversal member of the MKey or of a level of it,
  which is how the sparing test already reads a whole entry), the law has no counterexample, with
  or without a premise that excludes the worlds of § 3. No twin was written for that form, so the
  green is unwitnessed.

## § 5-the-identified-in-kills-find-no-world-by-construction

`kill_disjoint_is_sound_identified_in` and `kill_same_is_sound_identified_in`.

- `fnd-a-true-supply-implies-identified-in` (+SURE at `6 but 4 Int`, a check with a satisfiable
  twin) — for an MKey-Primary that has an MParent, the truth of the supplied instance (the MKey's
  MReferent is held by the instance's MReferent) and of `:yields` imply the truth of
  `:identified-in` (the MReferent is held by some MReferent of an MKey of the MSort). An MKey with
  no MParent reads UNKNOWN. So a world in which `:identified-in` is the one false statement holds
  no answer that the falsity reaches. `312e` § 6 predicted this for both kills and § 11.2
  measured the SAME one.
- `fnd-blame-always-lands-on-the-supplier` **[CONDUCTOR]** — the design's own table prices a false
  `:identified-in` as a wrong SAME or DISJOINT of the shape's owner (`311:5.2`). As mechanized,
  the statement that is false behind every such answer is the supplied instance, whose speaker at
  the bind seat is whoever wrote the bind. Where an owner declares the wrong MSort for a shape,
  every supply that fits the declaration is false, and the attribution names the supplier.
  `271:rul-sin-ordering` ranks a mis-attributed error above an unattributed one.
- A factoring was probed and not applied: a supplied instance is true when the MReferent is held
  by the instance's MReferent, or by no MReferent of an MKey of the declared MSort. At
  `5 but 4 Int`: under that sentence the DISJOINT kill of `:identified-in` is satisfiable, and
  that sentence with a true `:identified-in` is the present sentence (a check, no
  counterexample). So no law moves, and each party answers for what that party alone knows: the
  owner for the MSort, the supplier for which instance.

## § 6-the-kills-that-earlier-ledgers-already-hold

Not re-derived here. `kill_same_is_sound_root` (`312e` § 6); `kill_same_is_sound_closes_lends`
(a marked reading, `312d:enc-one-instance-is-one-atom-for-now`);
`kill_sparing_is_sound_finishes_entailment` (`312e` § 16, and § 4 above);
`law_exclusion_readings_agree` (a question whose answer is its counterexample, `312ch` item 11).

- **[CONDUCTOR]** one pattern covers § 3's alias closure, § 5, the `:root` kill, and the finished
  record: where the truth sentences of two statements overlap, a kill that falsifies exactly one
  statement cannot isolate the weaker, and every wrong answer is attributed to the stronger. A
  kill that finds no world is then a measurement of which party the model can never name.

## § 7-the-book-past-the-translator

- A builder (Opus) changed assay so that a book's universe holds the words of its own lines and
  of the claims, in a words module of its own (`notes/30Y` § 2.3). The book
  `two_files_one_filesystem` goes from 71 words to 9, and its run now translates past the point
  where Alloy refused the universe; at the hot tier's 120 s it timed out in translation, as a book
  at ten atoms did before the error. The change moves the key of every book row of every
  document and of each corpus book, and of no law. Both gate legs exit 4 on the stale locks alone.
- Open, raised by the builder: `Shword` is also the value domain of `MKey.mValue`. A book now
  offers the solver fewer words than before. Every book of 311w pins every MValue today, so
  nothing moves; a later book that leaves an MValue free is checked against fewer values.
- The builder's deviations, each taken by the conductor as within the brief: a words module for
  each book and for the corpus, which reserves the module prefix `words_`; the null command's
  word minted once where a text already names it; the gate run as its two legs in series.

## § 8-the-supplied-parent-kill-of-the-sparing-law

`kill_sparing_is_sound_supplies_parent`, a timeout in every lock until the ceiling rose.

- On CI it finds no world at its written scope (ten statements, five levels) and none at fourteen
  statements and five levels. So `316a:ask-is-the-supplies-parent-kill-starved-of-statements`
  is answered: not of statements.
- `sus-the-kill-wants-a-second-store` (~SUSPECT, by hand; a probe at six levels is in flight on
  CI) — § 5's overlap, read from the other end. Where the supplied instance is the one false
  statement, `:identified-in` stays true, so some other MReferent of an MKey of the declared MSort
  holds the thing. A spared world needs a MRoot's MWorld (a readset that ends at the MRoute is ⊤)
  and the MRoute that every MVantage has, so the written MKey, its supplied store, the read MKey,
  the second store, and two MWorlds are six levels.
- The probe at fourteen statements and six levels did not answer: a timeout in solving at
  17400 CPU seconds on CI, one run. So the suspicion is neither confirmed nor refuted, no scope
  is changed for it, and the kill stays an accepted red. A cheaper test of the same suspicion,
  not run: the kill's body at five levels with the conditional supply sentence of § 5, or the
  kill's world pinned as a book.

## § 10-what-the-conductor-asks-for

All **[CONDUCTOR]**, put to the human 2026-12-01, no reaction yet. Each is an edit under `specs/`
and waits for the human's authorization of that one edit.

- `ask-a-second-command-at-twelve-statements` — each soundness law that runs at six statements
  gains a second command at `5 but 4 Int, 12 Claim`, as the sparing law and the walk's DISJOINT
  law already have a second command. A raise, no bound lowered. Six of the eight are green there
  today; the two of § 3 and § 4 land as counterexamples until repaired or held.
- `ask-the-route-law-names-the-composite-hole` — the untouched-route law's premise and twin name
  `hole_composite_keys_with_same_parts_refer_differently`, as the laws of `compare()` do.
- `ask-the-supplied-parent-kill-gets-a-sixth-level` — only if § 8's probe finds a world there.
- `ask-the-region-form-reads-the-leaf`, `ask-invalidation-reads-a-whole-entry-by-region`, and
  `ask-the-supply-answers-for-the-instance-alone` — the probed repairs of § 3, § 4, and § 5. Each
  changes a definition or a truth sentence, so each is a design act for a sitting and none is a
  sizing change. Until then the worlds of § 3 and § 4 are owed a `hole_` predicate each, if the
  second commands above are to be green.
- The kills of § 5 and the alias kill of § 3 stay accepted reds until the sitting that works
  their statements.

- **[HUMAN]** the simple changes are acked, each one, to be done at once; the design acts go in
  the pile. Applied under that ack, one commit: a second command and twin at
  `5 but 4 Int, 12 Claim` for the eight laws of § 2, each twin asking for its law's first twin's
  world with more than six statements in force (a new predicate,
  `moreThanSixStatementsAreInForce`, seven different statements in force); the composite hole in
  the premise and twin of both commands of the untouched-route law and in its two kills of
  `311w`. Measured before the commit, on the workstation: every new twin satisfiable, the first
  route twin and both edited kills still satisfiable. The second commands of the region law and
  of the untouched-route law return the counterexamples of § 3 and § 4; they stand as stated
  laws that are not yet true, and the next lock records them so. The sixth level for the
  supplied-parent kill waits for § 8's probe.

## § 9-the-lock-that-ci-holds-ready

- The official pass over the three raised laws and the two-hour ceiling ended as
  `notes/316a` § 12 expected. Moved: `law_disjoint_is_sound_at_unequal_depth` from a timeout
  to no counterexample; the supplied-parent kill and the alias kill from timeouts to unsat, each
  against `expect 1`. The three raised laws are green at their new scopes. The five rows of the
  book stay errors. **[TYPED]**, the report of § 3 and § 8 read: "commit the most recent lock";
  "the point of a lock is to move with the tip". Committed; the pass over the assay change of
  § 7 is the next lock.
- **[TYPED]** on § 10: "not dispatching any of the design-requiring findings right now, they go
  in the pile."
