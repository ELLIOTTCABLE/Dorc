# 316dc — Neutral review of resolutions routed through state

Reviewed tree `0f8fe789705a714b4a9817e9d40309171982d6c9` against `ai/main` at `6f887a7abcc89ecc84215c1c07279b71ce1c6643`.

Source grades below distinguish direct evidence from reports of evidence. A means the relevant primary text or executable definition; B means the builder's account, not an independently reproduced measurement. Certainty grades on findings concern my conclusion, separately from source authority.

- [A-current-identity-specification](../../specs/311-identity.assay.md): current fences and their translations.
- [A-current-identity-tests](../../specs/311w-identity.tests.assay.md): pinned books, kills, and witnesses.
- A-earlier-identity-specification: `git show 6f887a7abcc89ecc84215c1c07279b71ce1c6643:specs/311-identity.assay.md`, compared with the current fences.
- A-human-product-contracts: [DESIGN](../../DESIGN.md), [USER_STORY](../../USER_STORY.md), [KNOBS](../../KNOBS.md), with [README](../../README.md) and [IMPLEMENTATION](../../IMPLEMENTATION.md) for product context.
- [A-specification-reading-praxis](../plans/30Z-specification-praxis.md): what the fences, residue, premises, and bounded checks establish.
- [B-builder-decision-ledger](316b-what-a-reference-rests-on-ledger.md): especially §§ 7–9; earlier proposals are not treated as the final design.
- [B-recorded-solver-measurements](316a-alloy-checking-speed-ledger.md): § 15, including its unresolved commands.
- [A-official-alloy-tutorial](https://alloytools.org/tutorials/online/maintext-FS-2.html): Kagi retrieved the official distinction between constraining a model with a fact and checking an assertion about it. The detailed assessment below rests on the repository's actual definitions and its own checking praxis.

## Findings

`one-test-removes-special-exceptions`

+SURE — correctness and value; for the change.

The replacement is substantive reuse. `311:2.6-may-write-the-writeset` defines `survivesBy` over `VouchedFact`; `ResolutionFact` inherits that species; and `311:3.3-invalidation-three-mutator-species` defines invalidation by missing resolutions or failed survival. There is no surviving routing/token/lifecycle decision beside it. The same flag, readset closure, writeset closure, entailment, and disjointness now govern both kinds of fact. `survivalIsSound` also quantifies over both kinds, rather than checking only verdicts selected by `spared`.

The old `tokenInvalidatedBy` asked about strict store ancestors, while `routingInvalidatedBy` asked about traversal members, catalog fallback, and open lookup bodies. A root with none of those dependencies could retain authority without accounting for what kept its referent stable. The old persistence theorem then excluded movements not explained by its `namedBy` inventory. The replacement makes the dependency account explicit and lets it include reads through another lookup. `311w:3.3.3-a-book-a-name-stale-through-a-second-lookup` exercises precisely that separation: the write misses the verdict's direct backing and the first resolution's marked read, but hits the second resolution's backing. A sibling remains spared.

This is a better abstraction for an oracle engineer describing a lookup that reads configuration or another name. It replaces three separate approximations of what keeps a name stable with the ordinary dependency account. The old fences already applied their rules without an author-supplied mutator classification; removing such a classification is not a new benefit. Nor is this evidence that more commands now elide: the demonstrated improvement here is refusing unsupported retention while preserving one independent survivor.

Evidence: A-current-identity-specification, the fences named above and `311:1.7-resolution-and-its-traversal`; A-earlier-identity-specification, `routingInvalidatedBy`, `tokenInvalidatedBy`, and `namedBy`; A-current-identity-tests, the second-lookup book.

`persistence-retains-a-world-premise`

+SURE — correctness; against an unconditional reading of the result, without opposing the abstraction.

`isTrue[ResolutionFact, i]` checks the coverage of actual dependencies by marked reads. It does not itself relate a resolution's answer at two instants. That bridge is the separate premise `everyKeyMovesOnlyWhereAWriteAffectsWhatItsResolutionsDependedOn`. For a fully vouched chain, a changed referent requires a write affecting some dependency in `resolutionsBehind[k]`. The model does not derive that relationship from a lookup body: it holds neither that body nor its state-to-answer function.

The premise is more principled than the old list of names a mutation had to touch. It admits indirect effects and aligns the temporal claim with ordinary fact dependence. Nevertheless, routing through state does not mechanize the proposition that these are all the real state inputs to name resolution. The bridge remains an assumption about the world. `311w:3.6-tests-of-a-key-not-stale-refers-as-at-the-probe`'s kill `kill_unstale_key_refers_as_at_the_probe_by_a_move_that_no_write_accounts_for` explicitly removes it, separately from the false-resolution kill.

The theorem also assumes truthful contracts at the probe, truthful completion records at execution, runtime-order coverage, and the named hole exclusions. Timeless `affects`, `holds`, `passes`, and `dependsOn` remain the acknowledged approximation in the final paragraph of `311:3.6-a-key-not-stale-refers-as-at-the-probe`. An implementer cannot read its result as handling arbitrary external churn or newly acquired dependencies. These limits fit the product's deliberate, attributed trust boundary; they must remain visible when describing what was checked.

Evidence: A-current-identity-specification, `isTrue[VouchedFact]`, `everyLevelBehindIsVouched`, the movement premise and persistence assertion; A-current-identity-tests, the two distinct persistence kills.

`stale-writers-remain-outside-the-law`

+SURE — correctness; against treating the change as a complete persistence solution. This is retained debt, not a newly discovered regression.

The new dependency graph follows the reader's resolutions. It does not repair a writer whose at-most entry now names somewhere else. `hole_a_site_writes_through_a_key_that_has_moved` excludes any execution with a moved at-most entry, even if the particular query under review is unrelated to that entry. Thus the persistence law gives no conclusion about an entire world containing such a writer.

The surviving bad case is concrete: `ln -sfn r2 /srv/current; cp ./new.conf /srv/current/config; cmp -s ./golden.conf /srv/r2/config`. In `311w:3.6.3-a-book-a-link-repointed-and-then-written-through`, the fences spare the last fact across the `cp` while `cp` writes its dependency. Added resolution vouches deliberately keep that wrong sparing observable. A blanket conservative default has not hidden the example.

`311:3.3.2-a-writer-whose-own-lookup-is-stale` specifies widening that entry to its nearest unstale catalog ancestor, given whole, or to top. It explicitly says no law reads this rule. The admin's drift-day execution is where this omission matters; the engineer's perfectly truthful statement about what `cp` writes at execution does not rescue a comparison made against the old target. The ruled widening is a more direct next step than restoring the old three invalidators. It still needs a successful mechanization and a selective-survival example showing unrelated entries remain useful.

Evidence: A-current-identity-specification, the named hole and residue; A-current-identity-tests, the repointed-and-written-through book.

`conservative-defaults-have-visible-costs`

+SURE — value against, correctness for withholding unsupported authority.

An unvouched name now becomes stale after any potentially preceding MSite, including a site with a closed empty writeset. With the flag absent, even a vouched name fails survival after such a site. These follow respectively from the two cases of `invalidatedBy` and the unconditional `flagged` conjunct of `survivesBy`; neither tests whether the site actually writes. `311w:2.6.6-a-book-two-volumes-and-nobody-vouches-the-id` pins the empty-writeset loss. `311w:2.6.7-a-book-two-volumes-without-the-flag` pins the flag loss across a disjoint write.

This extends the loss beyond elision across mutating walls: `compareAt` also returns UNKNOWN when either key is stale. It can remove a later SAME conclusion even when the preceding command is read-only. I have not established which full-product consumers use that answer, so I do not infer that all ordinary read reuse is lost in the implementation.

For the admin, more guards preserve runtime checking but leave commands in the plan. USER_STORY's stage-2 discussion explicitly distinguishes that from saving attention. For the engineer, describing a harmless operation's writes is insufficient if the reader's vocabulary has not supplied resolution vouches. The old two-volume example obtained retention without the additional resolution fact; the new positive example requires it. That is a real purchase price under `KNOBS:kBURDEN` and `KNOBS:kHALVES`, not merely renamed machinery. The ledger records this conservative floor as deliberate.

~SUSPECT — value; a narrow alternative merits comparison. Preserve resolution authority across a proved empty effect only under an explicit world premise that no referent changes without a book write, independently of whether its resolution was vouched. The current movement premise is conditional on complete vouch coverage, so adding only an empty-writeset exception would not justify this alternative. It needs its own law. This would recover read-only prefixes without restoring an implicit root exemption or relaxing survival across real mutation.

Evidence: A-current-identity-specification, `survivesBy`, `invalidatedBy`, `compareAt`; A-current-identity-tests, the three two-volume books; A-human-product-contracts; B-builder-decision-ledger § 8.4.

`author-effort-moves-into-vocabularies`

~SUSPECT — value; mixed, with a burden that the positive examples do not yet price.

Every level of every marked read in the dependency closure needs a resolution, including cells and primary store ancestors. A cell's MSort owner speaks its resolution; an MScheme owner speaks its lookup's resolution. This correctly locates specialist work with the vocabulary owner rather than requiring the admin to understand each dependency. One published description can benefit many books. It also makes the stage-5 footprint payoff depend on more stage-6/7 vocabulary work than a reader of the simple progressive story might expect.

The favorable possibility is narrower invalidation than the old ancestor rule: a store's identity can depend on state untouched by a write to one of its contents. The old rule could collide merely because the written key and store failed to compare DISJOINT. The new rule can instead examine the resolution's actual backing. But all ancestor resolutions must themselves be adequately backed. A self-backed ancestor that collides with every child write recovers no such precision.

I found a retained positive root-volume book and the second-lookup book's independent sibling. I did not find a paired book demonstrating a non-root, same-store case where this change retains a fact that the old rules discarded. Such a book would distinguish a practical precision gain from the architectural possibility. It would also expose the number and ownership of declarations required to buy it. The cost concerns cross-wall retention, not proof that an admin's initial in-book guard or before-wall convergence reward disappears.

Evidence: A-current-identity-specification, `levelsOf`, `everyLevelReadThroughIsVouched`, and resolution ownership; A-earlier-identity-specification, `tokenInvalidatedBy`; A-current-identity-tests, the cited positive books; A-human-product-contracts, USER_STORY stages 3 and 5–7.

`cycles-are-part-of-the-base`

+SURE — correctness and value; for the finite closure treatment, against an indiscriminate acyclicity repair.

Every surviving dependency fact has nonempty marked reads, because an empty readset is top. Every marked read includes itself in `levelsOf`, and every such level must have a resolution. Therefore every fact reachable through `readsThrough` has an outgoing resolution edge. In a finite Alloy world, following those edges eventually reaches a cycle. Some cycle is consequently necessary for any nonempty surviving dependency closure; it need not pass through the original verdict.

The positive volume book supplies the simplest base: a resolution marks its own key. The implementation of survival does not recursively call itself and hope that this succeeds. It computes a finite relational closure and requires every member to be undisturbed. Together with the separate movement premise, that is not by itself a circular proof of unchanged answers.

The fences also permit longer cycles and impose no same-speaker condition on a cycle. The latest ledger leaves that author-composition question unbuilt; its earlier discussion is not a binding restriction silently implemented here. Banning all cycles would destroy the current base case. A proposal to restrict multi-party cycles needs to state what evidence substitutes for the removed dependency paths and demonstrate retained useful worlds.

Evidence: A-current-identity-specification, `readsetIsTop`, `levelsOf`, `readsThrough`, `dependencyFacts`, and `survivesBy`; A-current-identity-tests, `311w:2.6.5-a-book-two-volumes-of-one-issuer`; B-builder-decision-ledger §§ 7.3 and 8.3.

`additional-resolutions-can-remove-retention`

+SURE — correctness of the reading; ~SUSPECT — value against, pending the intended meaning of multiple resolutions.

`resolutionFacts[k]` returns every in-force resolution of the key. `readsThrough` includes all of them, and both survival and invalidation require all to survive. Starting from the positive volume example, adding a second truthful resolution of the read id whose marked backing includes the written volume can destroy retention. No false claim is necessary; a more conservative dependency description suffices.

That is sensible if the records jointly describe one measurement's dependencies. It is unnecessarily restrictive if they represent independent, complete ways to establish the same answer. The fences do not distinguish those interpretations. The latter interpretation also puts this rule in tension with the monotonic improvement described in `KNOBS:kBURDEN` and USER_STORY's library-install discussion. It is not proof that installing any oracle violates that promise: admission and replacement of these records are outside this model.

A possible alternative is to select one complete supported derivation, retaining conjunction within it and requiring agreement between competing answers. Replacing the present universal condition with a bare existential would be wrong for joint dependencies. First make the distinction explicit, then compare the worlds each interpretation preserves.

Evidence: A-current-identity-specification, `resolutionFacts`, `readsThrough`, `survivesBy`, `invalidatedBy`; A-human-product-contracts; B-builder-decision-ledger § 9.2, which identifies the universal reading as a builder choice.

`empty-reads-disagree-with-prose`

+SURE — correctness; against the translation, low severity for survival.

The translation at `311:2.5-may-read-the-readset` says the vouch is true when no actual dependency lies outside what the marked reads refer to. The fence instead says `some f.markedReads implies f.dependsOn in f.markedReads.mRefersTo[i]`. With no marked reads and a nonempty dependency set, the fence is true and the translated condition is false.

The implication predates this change for verdict facts, but the change extends it to resolutions while reusing the unqualified sentence. This matters to what a green contract premise means. It is not an identified false-survival path: `readsetIsTop` independently rejects the empty set. Reconcile the sentence and predicate explicitly, preserving whichever unmarked-fact semantics are intended.

Evidence: A-current-identity-specification and A-earlier-identity-specification, `isTrue` and `readsetIsTop` in § 2.5.

`attribution-has-not-followed-dependencies`

+SURE — correctness of the coverage observation; ~SUSPECT — value against if the existing support sets are treated as complete explanations.

`311:3.5-committee-law-and-attribution`'s `chainSupport`, `sameSupport`, and `disjointSupport` contain no `ResolutionFact`. There is no parallel fence assembling the support of a survival from `dependencyFacts`. The normative promise that every SAME names its resolver calls and every survival names the claims it rests on therefore exceeds the support machinery inspected here.

This is partly older residue, not evidence of a wrong disjointness answer. But the new dependency graph makes it more consequential: an admin seeing a late guard needs to distinguish a touched lookup dependency from an unvouched level, an open readset, and the absent risk flag. An engineer needs the failing dependency's owner, not just the owner of the final tool. The false-resolution kills test that truth matters; they do not test whether the aid plane identifies the responsible claim. A derivation trace covering the new edges would make the common-test architecture pay back in explanation as well as checking.

Evidence: A-current-identity-specification, the § 3.5 support functions and normative attribution sentences; A-current-identity-tests, resolution kills; A-human-product-contracts, the surviving-line explanation requirement.

`green-results-have-specific-boundaries`

+SURE — correctness; against treating recorded green as complete verification, for the corrective scope accounting.

The measurements in B-recorded-solver-measurements § 15 are more informative than a pass count. They report twenty-one laws without counterexamples, two accepted counterexamples, several kills with no world, and two commands without definite answers. Most importantly, persistence at five atoms and thirteen statements exceeded 7200 CPU seconds. Its satisfiable twin does not turn that timeout into a pass. The eleven-statement command supplies a narrower completed result, not the missing thirteen-statement result.

There is demonstrated starvation from this exact change: the extra resolution statements made `law_exclusion_readings_agree` lose its known counterexample at ten statements. It returned at eleven and above; the command was raised to twelve. An inhabited premise twin was insufficient to detect that loss. That observation warrants auditing each retained law and kill for the new statement cost, particularly non-root and multi-resolution worlds. It does not justify dismissing all the existing checks as vacuous.

The three added books are useful discrimination evidence. The ledger reports each satisfiable and each killed by removing the intended condition in scratch copies: missing-resolution invalidation, the flag, or read-through edges. The loop book is weaker for the new dependency mechanism: nobody vouches its resolutions, so each site already invalidates the path. It still checks the need to account for later-in-book executions, but it no longer isolates a routing-dependent invalidation from a harmless earlier read. A vouched counterpart is owed before calling that behavior specifically exercised.

Evidence: B-recorded-solver-measurements §§ 15.3–15.6; A-current-identity-specification, command scopes and twins; A-current-identity-tests, the three added books and `311w:3.6.2-a-book-a-link-repointed-in-a-loop`.

`tabulation-preserves-the-inspected-expressions`

+SURE — correctness of the inspected substitutions; for the re-encoding. This is not a fresh solver equivalence result.

For the spread table, joining `r` to `{r, m, k | k in spreadsTo[m, r]}` recovers exactly the old edge relation `{m, k | k in spreadsTo[m, r]}`. The writeset closures use the same seed and closure operator. The at-test join expresses the same existential image as its former comprehension. The region, walk, and comparison tables likewise enumerate their defining answers and project on the same arguments. I found no changed exclusion boundary, swapped argument, or changed closure in those substitutions.

Replacing the single `Tables` atom and its defining facts with total function tables also removes an otherwise unused atom. No explicit `univ` or `iden` use occurs in the inspected identity source; the relevant closures are rooted in typed key sets. The ledger independently reports comparison checks, inhabited witnesses, and a search of compiled modules. Its bounded checks corroborate the direct expression argument; they do not replace it.

The raised statement scopes and extra smaller persistence command are changes to what gets checked, not part of this equivalence claim. Their limits are stated separately above.

Evidence: the specification diff's `spreadTable`, `unexcludedSpreadTable`, `writesetTable`, `writesetAtTestTable`, `regionTable`, `walkTable`, and `compareTable`; B-recorded-solver-measurements § 15.2.

## Checks not completed and probes still owed

+SURE — The supplied `mise run assay-quiet -- specs/311-identity.assay.md specs/311w-identity.tests.assay.md` failed in this sandbox before compilation: `mise` panicked loading configuration with OS error 5, Access is denied. No solver world or fresh check result in this report was obtained locally. Recorded results above are explicitly attributed to the ledger.

The following probes would use a scratch copy of the compiled module, with at most five atoms of each modeled species. Statement bounds would be stated separately, with an inhabited witness for the behavior being tested; a bound too small to seat the requested world would be reported as such.

- `empty-vouch-truth-witness`: one in-force resolution with no marked reads and a nonempty actual dependency set; ask that its truth predicate holds and survival fails. This isolates the prose mismatch from the conservative survival gate.
- `vouched-loop-discrimination-witness`: a root name, its backing name, and an unrelated name; all resolutions supplied; a harmless read followed in book order by a mutation inside a loop. Require the read not to invalidate, the mutation to invalidate, and runtime-order coverage to matter at the earlier site. Keep the harmless sibling eligible.
- `resolution-cycle-survival-witness`: two resolutions reading through each other, first under one owner and then under different owners; compare a disjoint write with a write touching either dependency. Separately check that every surviving fact reaches some cycle. This distinguishes admitted graph structure from a hypothesized false survival.
- `additional-resolution-retention-witness`: reproduce a positive root-volume world with one resolution, then compare the decision with a second truthful resolution carrying conservative extra backing. Keep the key, world, flag, and writer unchanged; explicitly model the two in-force selections rather than pretending to mutate Alloy's global `InForce` in one evaluation.
- `absent-name-creation-witness`: a key referring to none at the probe and to an object after a write to its vouched lookup backing. Require the full movement premise and inspect whether invalidation withdraws authority at a removed site's arrival. Absence must be tested as an answer, not omitted because it has no referent.
- `old-rule-precision-comparison`: supply enough resolution backing for a non-root key to survive a sibling write that the old ancestor rule rejected. First establish that such a world fits five keys; if it does not, retain the product question rather than weakening it into a root-only example.

## What the inspection did not establish

+SURE — I found no independent false-survival world satisfying all the new theorem's premises and exclusions. I also found no direct survivor decision that reads the world-only `dependsOn` field, no new independent mutator-classification test hidden beside survival, and no evidence that the tabulation edits changed the inspected answers. Those are inspection results, not unbounded correctness proofs.

+SURE — I did not find an executable lookup-body model establishing the movement premise; a mechanized stale-writer repair; a complete new-dependency attribution law; or a named book settling multi-party resolution cycles or alternative resolution derivations. I found no completed thirteen-statement persistence result in the supplied § 15 record. The model's static declarations and probe-indexed truth assumptions also do not establish a scheme for refreshing resolution evidence after mutation.
