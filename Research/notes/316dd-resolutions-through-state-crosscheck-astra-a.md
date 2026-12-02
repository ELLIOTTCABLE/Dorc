# 316dd — Resolutions through state: adversarial review

Reviewed `0f8fe789705a714b4a9817e9d40309171982d6c9` against `ai/main` at
`6f887a7abcc89ecc84215c1c07279b71ce1c6643`. This is an independent, single-reviewer
reading. No new solver result is claimed below.

`+SURE` marks a directly inspected fact or a deduction from the fences; `~SUSPECT`
marks an interpretation or an unresolved engineering judgment. A deduction about
an arbitrary model instance is distinguished from a solver-produced instance.

Evidence references:

- [A-current-identity-fences]: [311](../../specs/311-identity.assay.md) and
  [311w](../../specs/311w-identity.tests.assay.md), including their headed prose.
  Primary evidence of the specification, not evidence that a book is satisfiable.
- [A-previous-identity-fences]: the same paths at the `ai/main` revision above,
  read with `git show`; primary evidence of the previous design.
- [A-committed-result-records]: [the law lock](../../specs/311-identity.lock.json),
  [the test lock](../../specs/311w-identity.tests.lock.json), and their measured
  siblings. Primary records for the revision each names.
- [C-author-design-account]: [316b](316b-what-a-reference-rests-on-ledger.md),
  especially §§ 7–9. Author claims and recorded decisions, checked against the fences.
- [C-author-performance-account]: [316a](316a-alloy-checking-speed-ledger.md) § 15.
  Reported measurements; I did not independently reproduce the CI runs.
- [A-project-acceptance-criteria]: the root design documents and
  [30Z](../plans/30Z-specification-praxis.md). These establish what the project
  promises and what a specification result means.
- [A-alloy-scope-documentation]: the official
  [check-command documentation](https://alloytools.org/tutorials/online/sidenote-format-check.html)
  and [unsatisfiable-core documentation](https://alloytools.org/quickguide/unsat.html),
  retrieved as primary-source excerpts through Kagi. Checks are bounded; vacuity
  requires a separate investigation.

The prescribed `mise run assay-quiet -- specs/311-identity.assay.md
specs/311w-identity.tests.assay.md` could not start in this sandbox: mise panicked
in configuration loading, `src\config\config_file\mod.rs:525`, with Windows
error 5, “Access is denied.” No solver was started. The final section gives the
small probes I would run; none of their expected outcomes is a measurement.

## Finding: movement-still-needs-an-extra-premise

+SURE — Correctness; against treating this as a completed grounding of resolution
truth, but not a counterexample to the conditional persistence theorem.

In `311:2.5-may-read-the-readset`, the entire truth condition of a resolution is
the inherited `isTrue[f: VouchedFact, i]`:

```alloy
some f.markedReads implies f.dependsOn in f.markedReads.mRefersTo[i]
```

That relates dependencies to marked names at one instant. It does not relate
`f.resolutionOf.mRefersTo` at different instants. The missing temporal connection
is supplied separately in `311:3.6-a-key-not-stale-refers-as-at-the-probe` by
`everyKeyMovesOnlyWhereAWriteAffectsWhatItsResolutionsDependedOn`. That premise
says that a moved, fully vouched key must have a write affecting something in
the union of its resolutions' transitive dependencies. No `isTrue` predicate
establishes it. The prose expressly calls it neither a party's statement nor an
axiom about sh. [A-current-identity-fences]

The distinction matters to attribution. The test
`kill_unstale_key_refers_as_at_the_probe_by_a_move_that_no_write_accounts_for`
in `311w:3.6-tests-of-a-key-not-stale-refers-as-at-the-probe` keeps every statement
true at the probe, every execution's completion record true, the engine-order
premise, and the exclusions of the held holes. It negates just this movement
premise and asks for an unstale key that has changed referent. The author reports
that kill satisfiable. Thus the author is already reporting precisely the
boundary that a broad “all statements true means no wrong answer” reading would
miss. [A-current-identity-fences; C-author-performance-account, § 15.4]

~SUSPECT — The premise is a reasonable intended semantics of actual dependency
for a deterministic lookup in the stipulated world. It need not be another user
annotation. But calling `dependsOn` the actual dependencies does not mechanize
that semantics: the current fences allow arbitrary assignments to that relation
until this extra premise is applied. The remaining work is to establish the
connection from lookup evaluation, or clearly adopt it as an explicit world
assumption with a defined failure boundary. The model cannot yet tell an author
which local declaration is false when that connection fails.

+SURE — The previous design was conditional here too. Its persistence theorem
excluded `hole_a_key_moves_and_the_site_writes_nothing_its_lookups_name`.
Replacing that exclusion with an explicit dependency-based premise is a change
in the assumed semantics, not a proof from the old contracts that the problem
has disappeared. The new premise is more appropriately expressed in terms of
state dependencies, but a smaller count of predicates named `hole_...` is not
itself a correctness result. [A-previous-identity-fences, § 3.6]

## Finding: every-survival-reaches-a-cycle

+SURE — Correctness and value; exposes an unavoidable design commitment, not an
automatic unsoundness argument.

Every surviving fact reaches a cycle of resolutions. This follows without
depending on the chosen bound:

1. `survivesBy[l, f, undisturbed]` requires every member of
   `dependencyFacts[f]` to be undisturbed.
2. Each such member has a nonempty `markedReads`, because `readsetIsTop` treats
   empty marks as top and `undisturbedBy` rejects top.
3. `levelsOf` contains the marked keys themselves. The completeness condition
   requires an in-force resolution for each such level.
4. `readsThrough` includes those resolutions, so every node reachable from a
   survivor has an outgoing edge to another reachable node.
5. This finite graph therefore reaches a directed cycle. After its first edge,
   every node is a `ResolutionFact`.

These are the fences `readsetIsTop`, `levelsOf`, `readsThrough`,
`everyLevelReadThroughIsVouched`, and `survivesBy` in
`311:2.5-may-read-the-readset`, `311:2.9-the-traversal-and-the-region-test`, and
`311:2.6-may-write-the-writeset`. [A-current-identity-fences]

The positive volume book makes the cycle explicit: its resolution has
`resolutionOf = k_vol_0a1` and `markedReads = k_vol_0a1`, so it reads through
itself. The new chained-lookup book terminates its useful branches in the same
kind of self-cycle. Neither is an acyclic foundation hidden elsewhere.
[A-current-identity-fences, `311w:2.6.5-a-book-two-volumes-of-one-issuer` and
`311w:3.3.3-a-book-a-name-stale-through-a-second-lookup`]

The useful distinction is between preserving a measured fact around a cycle
and manufacturing its initial truth from that cycle. The present survival test
does the former: the laws separately premise the truth of the vouched facts.
I could not derive “cycles imply unsoundness.” Conversely, a blanket repair
that rejects all cycles would reject every survival, including the positive
book. That cheaper-looking alternative is broken by construction.

~SUSPECT — The deferred policy for cycles across oracle authors is consequently
central. `316b` § 7.3 discusses responsibility for a whole cycle; § 8.3 leaves
the speaker seam unbuilt. The current closure contains no speaker test at all.
The review should not silently promote the earlier discussion into a rule the
experiment violated: § 8.4 authorized the experiment without these additions.
It should also not describe cycle policy as an exotic corner that can be
decided independently of ordinary survival. [C-author-design-account]

## Finding: a-stale-writer-still-defeats-preservation

+SURE — Correctness; against readiness of the merged model as an execution
specification. This is an inherited, explicitly held defect, not a newly found
regression in the refactor.

The fences still compare a writer's may-write entry using the probe's name.
`sparedBy` checks staleness of the fact's reads at its consumer site; neither
`writesetAgainst` nor `memberAnswer` substitutes a safe interpretation for a
writer's stale entry. `311:3.3.2-a-writer-whose-own-lookup-is-stale` states the
widening rule in normative prose and explicitly says that no law reads it.
[A-current-identity-fences]

The existing book `311w:3.6.3-a-book-a-link-repointed-and-then-written-through`
is the concrete attack:

```sh
ln -sfn /srv/r2 /srv/current
cp new.conf /srv/current/config
cmp -s golden.conf /srv/r2/config
```

Its pinned interpretation has the second command write `config_r2`, while the
probe's interpretation of its destination still names `config_r1`. At the
third site, the final outcome explicitly requires both `spared[l, f]` for the
`cp` site and `some (ofSite.l).writes & f.dependsOn`. The fact's own topic has
not moved. Keeping the read name fresh therefore does not repair the wrong
elision. This is what the fixture specifies; its inhabitation is reported by
the author, not independently solved here. [A-current-identity-fences;
C-author-performance-account, § 15.4]

The persistence theorem excludes this world through
`hole_a_site_writes_through_a_key_that_has_moved`. Its conclusion, unchanged
reference for an unstale key, would not itself establish that a verdict's
contents remain valid. The one-instant survival law also does not establish
preservation across a run with stale writer entries. A green for either law
must not be read as the missing end-to-end guarantee.

+SURE — There is nevertheless a real improvement: the old persistence exclusion
also removed worlds where any key named by a lookup had already moved. The new
closure follows those read-side dependencies, while the residual hole names
only writer entries. The chained-lookup book tests an undisturbed resolution
whose dependency is disturbed, and also retains a positive, spared sibling.
That is materially better than merely making every fact stale.
[A-previous-identity-fences, § 3.6; A-current-identity-fences,
`311w:3.3.3-a-book-a-name-stale-through-a-second-lookup`]

## Finding: rootness-never-earned-temporal-immunity

+SURE — Correctness and value; against restoring the old exemption merely to
recover its previous positive result.

For a primary key directly under an `MRootWorld`, with no crossed or placing
members and no open lookup read set, the old three rules have nothing to test:
`hasTraversalMembers[k]` is false, `identity[k].^mParent & MKey` is empty, and
the lifecycle rule likewise has no ancestor key. Even a top writeset cannot
invalidate such a key through those branches. That is a syntactic consequence
of the previous `routingInvalidatedBy`, `tokenInvalidatedBy`, and
`lifecycleInvalidatedBy`. [A-previous-identity-fences, § 3.3]

The root and token warrants constrain comparisons at an instant. They do not
say that the name keeps its referent between instants. The old movement hole
excludes the cases where that distinction matters; it does not supply the
missing temporal promise. A return to the old rules would therefore recover
an answer whose justification was absent.

The current volume book recovers the intended answer by adding a resolution
that names its dependencies. The dependency may be the target itself: the
model does not force every name to read an entire catalog. Thus the proposed
unification is not inherently incapable of preserving useful facts after real
writes. The test demonstrates a narrow abstract capability, not that a real
volume issuer has discharged all of those contracts.
[A-current-identity-fences, `311w:2.6.5-a-book-two-volumes-of-one-issuer`]

## Finding: empty-writes-lose-useful-preservation

+SURE — Value; against treating every lost result as removal of unsoundness.

A missing resolution invalidates a key after every site, without inspecting
whether the site's writeset is empty. With the flag absent, no resolution
survives any site either. Those are the first branch of `invalidatedBy` and the
first condition of `survivesBy`, respectively. This is stronger than refusing
preservation past an unknown or possibly interfering write.
[A-current-identity-fences, §§ 2.6 and 3.3]

The loss is pinned rather than hypothetical. The new book
`311w:2.6.6-a-book-two-volumes-and-nobody-vouches-the-id` supplies a true
`ClosesMayWrite`, no at-most entries, an empty writeset, and no actual writes
for its first `describe-volumes`. That site still invalidates the other
volume's read name. The flag is present. The negative result is consequently
not explained away by refusal to consent to the write closure.
[A-current-identity-fences]

~SUSPECT — A cheaper value recovery is worth evaluating separately from the
old root exemption: preserve names across a site established to write nothing,
under the appropriate consent and environment assumptions. An engine-proven
shell no-op is another possible source of such evidence; the present shared
model declares no engine-measurement foundation. Neither proposal requires
reinstating three species of invalidation. Neither is already justified by the
current movement premise, however: that premise only constrains keys whose
levels and transitive dependencies are fully vouched. For an unvouched key,
the fences still permit a change with no write. An exemption needs an explicit
world-stability premise or equivalent semantics before it can be called sound.
[A-current-identity-fences, § 3.6; `shared.assay.md` § 1]

The blanket flag and empty-read treatment were already state-side policies.
Reusing them for names exposes their price in more places; that is not evidence
that giving names a separate, weaker policy would be safe. The engineer now
owes resolution support at every level, and the admin can lose reuse even
across a harmless command. Those are different costs and should be evaluated
separately against `KNOBS:kBURDEN` and `KNOBS:kSURVIVAL`.
[A-project-acceptance-criteria; C-author-design-account, § 8.2]

## Finding: the-positive-books-do-not-establish-product-value

+SURE — Value; against both “the product is now useless” and “the useful
cases have been recovered.”

The positive volume book and spared sibling in the chained-lookup book defeat
the first claim. Both use flat root key spaces. The named-list-file stage-five
book still obtains `DISJOINT` between the list and status paths, yet refuses
sparing. It contains no resolutions, so its new negative answer does not test
whether a fully described, nested deployment can retain the status fact.
The earlier version already failed that scenario through the parent-token
rule; this refactor cannot be charged with newly destroying that particular
successful product capability. [A-current-identity-fences,
`311w:2.6.3-a-book-stage-five-the-list-file-named`;
A-previous-identity-fences, the same book]

The store-on-chain premise twin is also narrower than the product question.
It asks for a spared fact with a store ancestor, a nonempty dependency and a
real write. It does not require the write to a sibling inside that store.
Its reported satisfiability therefore does not answer the important
`apt-get update; dpkg -s nginx` case. [A-current-identity-fences,
`law_sparing_is_sound_with_a_store_on_the_chain_premise`;
C-author-performance-account, § 15.4]

~SUSPECT — The right value challenge is a positive counterpart of that nested
book: retain the fact after a sibling write with realistic resolution reads,
then remove each declaration needed for the gain. Self-marking every ancestor
is not an obvious solution: a sibling write compares against its own container
as overlapping, and the ancestor's self-marked resolution is disturbed. Other
state locations may solve that, but their declarations and ownership must be
shown, not assumed. This is a burden/precision tradeoff for oracle engineers,
and an attention/re-probing cost for admins. The existing flat examples do not
price it. [A-current-identity-fences, `levelsOf`, `readsetIsTop`, `walkOfKeys`,
and `survivesBy`; A-project-acceptance-criteria, DESIGN “Sensitivities” and
USER_STORY stage five]

## Finding: the-green-evidence-has-specific-limits

+SURE — Correctness evidence; against reading the result count as a completed
validation, and in favor of the author's explicit recovery of one false green.

Both committed locks name revision `2fec739a1c768d8ad5c21e3ce0ab4bd978cc2304`.
The law lock still contains `law_unstale_route_is_untouched` and the removed
lifecycle/token law, rather than the new resolution laws. Its old persistence
row says `no-counterexample` at thirteen statements. Those are results for the
old text; they cannot stand in for the new theorem. The specification's opening
sentence saying every command's results are in the adjacent lock is currently
false for the added commands. [A-committed-result-records;
A-current-identity-fences, introduction]

The author's more recent account is explicit: the new thirteen-statement
persistence check exceeded 7200 CPU seconds; an eleven-statement check returned
no counterexample, with a satisfiable twin. The thirteen-statement command is
still present. Keeping it is appropriate; its unanswered result remains owed.
The smaller result is neither nothing nor the larger result.
[C-author-performance-account, §§ 15.4–15.5;
A-current-identity-fences, § 3.6; A-alloy-scope-documentation]

The exclusion law is an especially relevant control. At ten statements it
reportedly turned green after adding resolutions, although no semantic repair
to that disagreement had been made. Its counterexample returned at eleven and
above, and the checked bound is now twelve. Its premise twin merely asks for
an entailing level and a contributing container; it does not require a spared
fact or a disagreement. A satisfiable twin of that shape could not protect
against starvation of the counterexample. The correction is evidence of useful
adversarial checking, not evidence that the other added declaration costs can
be ignored. [C-author-performance-account, § 15.3;
A-current-identity-fences, `law_exclusion_readings_agree` and its twin]

Also, the sparing and resolution laws call the same `survivalIsSound` predicate
at different scopes. Their twins exercise different witnesses, which is useful,
but their names are not independent arguments for correctness. The shared
sparing-hole exclusions continue to remove worlds from all of them. Finally,
30Z § 6, “lock is the ratchet,” defines a successful lock check to include accepted
reds. A successful job is not equivalent to every asserted law being true.
[A-current-identity-fences, §§ 2.6 and 3.3;
A-project-acceptance-criteria, 30Z § 6]

## Finding: the-prose-still-forbids-a-working-example

+SURE — Correctness of the specification's contract; against prose/fence agreement.

The normative sentence in `311:1.7.1-the-lookup-body-and-its-reads` still says,
“A MResolution's target object is not its backing.” The positive volume book
has the target's own key as its only marked read and the target's referent as
its only `dependsOn` member. Its translation explicitly says so. The blanket
prohibition and that example cannot both describe the new model.
[A-current-identity-fences]

This is not a request to ban the example. The replacement concept deliberately
allows the state that determines a name to live in the named thing, a catalog,
or a bystander. The valid warning is that a target is not *necessarily* its
backing. Leaving the stronger sentence risks an implementer rejecting the
only sort of terminal support used by the current positive books.

## Finding: the-table-rewrite-survives-the-attack

+SURE — Correctness; favors the re-encoding on the definitions inspected.

I found no meaning change in the tabulations. For example, fixing `r` in
`{r, m, k: MKey | k in spreadsTo[m, r]}` leaves exactly the binary relation
formerly built inside `writesetAgainst`. The reflexive closure is immediately
joined from `seed[l]` in both forms. Likewise,
`writesetUnexcluded[l].(r.spreadTable)` is the old existential image in
`writesetAtTest`. `tabledRegionTest[D, x]` selects the same ordered arguments
used to define `regionTable`. [A-current-identity-fences and
A-previous-identity-fences, §§ 2.6 and 2.9]

The old `Tables` fields were fully fixed pair by pair by their defining facts.
The new comprehensions contain precisely those pairs and answers. Direct
search of the specification/shared/test text found no explicit `univ` or
`iden` consumer that would distinguish removal of the otherwise unused
`Tables` atom; the relevant reflexive closures are consumed through typed
joins. This supports the equational argument. I did not independently inspect
newly generated modules or reproduce the author's equivalence solves.
[A-current-identity-fences and A-previous-identity-fences, § 3.2;
C-author-performance-account, § 15.2]

Other attacks that did not produce a defect: a missing resolution fails the
explicit coverage test; an open lookup read set makes its resolution top;
a disturbed transitive resolution prevents its reader's survival; the flag is
not bypassed by using a resolution rather than a verdict. I found no new
counterexample to the revised laws *under all of their written premises*.
That is a limit of this review, not an assertion of soundness.

## Probes: probes-awaiting-an-executable-solver

The scratch module `.tmp/316d-panel/astra-a/review-probes.als` opens `species`.
It is intended to be copied beside `species.als` in a scratch copy of the
compiled directory. Every command uses `for 5 but 4 Int`; none raises `Claim`
above five. Run one command at a time with
`mise run alloy -- --timeout 300 --command <name> <file.als>` and retry exit 75.
The module has not been parsed or solved.

- `every_survival_reaches_a_cycle`: check the finite-graph deduction above.
  Expected no counterexample. Its separate `a_resolution_survives_an_empty_write`
  run demands an actual surviving resolution with nonempty dependencies, so
  the check cannot be advertised solely on an empty survivor set.
- `movement_without_the_extra_premise`: retain the persistence assumptions
  except the movement premise, and ask for an unstale key that moves after an
  execution writing nothing. Expected satisfiable; this would make the
  temporal-assumption boundary concrete at the smallest useful claim budget.
- `a_missing_resolution_loses_to_empty_writes`: ask for an invalidated key
  at a site with a closed, empty writeset and no resolution for the key.
  Expected satisfiable; tests the loss independently of the larger volume book.
- `empty_marks_are_not_a_closed_base`: check that no resolution with empty
  marked reads survives. Expected no counterexample.
- `tabulation_preserves_the_spread` and `tabulation_preserves_the_final_image`:
  compare the displayed old expressions with the new accessors. Expected no
  counterexample. These are checks of the rewrite, not of domain adequacy.

At this deliberately small claim budget, a missing witness is inconclusive
about richer chains and multiple authors. I would not use an unsatisfiable
multi-author-cycle probe here to settle the deferred speaker policy. The
nested sibling-write value challenge and the official persistence command
need their existing, larger statement budgets and a separate measured pass.
