# 316b — What a reference rests on: the item's ledger

> AI-authored (Fable 5.2, opened 2026-12-01 by a triage conductor, the human present). Notes-tier
> ledger for ONE held item of `specs/311-identity.assay.md`; it belongs to the conductor who takes
> that item. **[TYPED]** is the human's own words, verbatim, in double quotes. **[HUMAN]** is the
> human's position in the conductor's wording. **[CONDUCTOR]** is the conductor's and is not acked
> unless a human line beside it says so. Grades: +SURE / ~SUSPECT / -GUESS / --WONDER. Successors
> append sections; they do not rewrite an earlier one. Nothing here is ruled.

## § 1-the-item-and-why-it-was-chosen

### § 1.1-the-remit-of-the-triage

- **[TYPED]** the work: "attempting to burn down some of the general incomplete work and
  design-holes" around `specs/311-identity`.
- **[TYPED]** how an item is picked: "carefully balancing "most critical" (blocks other work / is
  large/central) against "most tractable" (is likely to have a concrete answer / isn't blocked by
  other open questions / that will result in monontonic progress and won't need to be rehashed
  after this sitting.)"
- **[TYPED]** what follows a pick: a second conductor finds the prior work on the topic, since
  "prior kernel-rounds have often touched upon identity topics in passing, or in a narrow setting,
  that are now being generalized, but accidentally being re-derived from first principals"; a
  third sits the design problem with the human.
- **[TYPED]** this ledger: "for this item alone".

### § 1.2-the-item

All **[CONDUCTOR]**, read from the fences and the ledgers named; the human has read it in chat
and has acked none of it line by line.

- The item is `316:ask-what-a-reference-rests-on`: the first hole of
  `311:3.6-a-key-not-stale-refers-as-at-the-probe`,
  `hole_a_key_moves_and_the_site_writes_nothing_its_lookups_name`.
- The engine's account of when an MKey still MRefers to what the probe saw is the three
  invalidation rules of `311:3.3-invalidation-three-mutator-species`. They read a write against the
  MTraversal members of the MKey's lookups, the MKeys above its identity, and its `looked-up-in`
  records. That account fails in both directions.
  - It withdraws too much. A write to one member of a parent-scoped store makes every sibling's
    MToken stale, since an MKey against its own container reads UNKNOWN. This is the item that
    `312f` § 12 holds as an acked problem statement, measured in `312f` § 6 and § 9.2.
  - It withdraws too little. With every statement true, an MKey can move at an MExecution that
    wrote none of those three kinds. `316` § 3.4 lists the worlds the solver returned: an MKey of
    a store moves when the MSite writes that MKey's own MReferent; an MKey that MRefers to
    nothing comes to MRefer; a natural MKey moves to a thing that a written thing holds; a write
    to a keyless thing beneath a whole-marked entry.
- No statement of the model says that an MKey's reference rests on nothing else. `312f` § 13.1
  found no store-sited statement that speaks naming; the human's challenge to that walk, and the
  questions of `312f` § 13.4 and § 14.3, stand unanswered.
- ~SUSPECT of one family with it: the three holes of `311:3.3` over a route and its catalog
  (`hole_natural_key_catalog_off_the_route`, `hole_a_route_off_the_catalog_reaches_the_thing`,
  `hole_unclosed_traversal_without_a_key_catalog`). Each is a place where what an MKey MRefers to
  rests on something that the rules do not read.

### § 1.3-why-this-item

All **[CONDUCTOR]**, as put to the human in chat. The human went on to open this ledger for the
item and reacted to no reason singly.

- `why-it-is-central` — by count, four of the eight holes of 311 are in this family. Two value
  items wait on it: two cells of one MParent, which the human typed "needs to be sat in thorough
  detail, with/alongside" the `312f` item (`316` § 20.2); and the cost of the ruled widening of
  `311:3.3.2`, which compounds with the token rule (`316` § 10).
- `why-it-is-no-longer-blocked` — `312f` § 13.2 found that no narrowing of the token rule could be
  checked while what an MKey MRefers to was timeless. It is indexed by instant now (`316` § 3 to
  § 9), so a ruling here can go red in the checker.
- `why-it-can-now-be-stated` — the human had no name for the hole (`312f` § 14.2) and asked that
  the closing member be defined before any test of whether it is needed (`312f` § 14.3). The
  worlds of `316` § 3.4 are that hole as instances.
- `why-a-ruling-could-hold` (~SUSPECT) — the nested-tops hole closed by filling an empty cell of
  the two-ended index with a closure (`316` § 12 to § 14). The ROUTE row of
  `311:5.1-by-what-is-true-in-the-world` has an empty store end at catalog level, and
  `312f` § 11.1 (typed, a sub-ruling) already seats knowledge of naming effects at the store.
  Whether the same move applies is the sitting's to test.
- `why-it-may-not-fit-one-sitting` (-GUESS two) — `312f` § 13.3's block-device case puts schemes
  of opposite sensitivity on one MSort, and the renamer there is a third store.
- Passed over, each for a reason: the composite hole (most tractable, ~SUSPECT the cell ruling of
  `316` § 1 applied again, and less central); what each effects closure means (`316` § 15 to
  § 17; central, and the human holds its rulings while the flag's design is open); the
  one-thing-beneath hole (coupled to what a right DISJOINT means,
  `314:ord-what-disjoint-means-is-put-with-the-thing-beneath`).
