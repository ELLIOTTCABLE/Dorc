# spike/ — Dorc implementation spike: working agreement

> AI: parts of this document are under re-litigation by `specs/311-identity.assay.md`; its § 4.2
> lists the passages. Nothing there is ruled. Build nothing new from a listed passage.

This `spike/` tree is a **disposable Rust implementation spike** of Dorc (the
spec-mining, static-analysis sh-orchestrator the repo-root docs describe). Its job is
to **surface design problems by building the hard parts** — never to become the
shipped tool. Goal-shape: academic-grade static-analysis work (CFG, monotone dataflow,
abstract interpretation, lattices), built **boring, defensive, careful, judicious** —
correctness (types + tests) over features; less code over more, never at the cost of
readability.

This file is *steering law*: the invariants, licenses, and rulings a task-focused
agent must not break while looking elsewhere. It is current-truth only, not a history
document (history lives in `Research/` + git); superseded rules are rewritten in
place, not bracket-annotated.

**Reading order** (do not skip): root `README.md` / `DESIGN.md` / `IMPLEMENTATION.md`
(human-authored ground truth — they outrank everything, including this file) →
`Research/LIVING_STATUS.md` (the live arc: charter pointers, dispatch state, current
gates) → this file → `spike/crates/<c>/AGENTS.md` for the crate you touch. Root
`KNOBS.md` = the named design-tension registry (reuse its slugs; never re-derive a
tension under a new name); root `AGENTS.md` = repo-wide agent law (terminology
firming, exclusion-check discipline).

**Registry discipline** (this file and all nine crate files): one rule per bullet,
each with a greppable slug; grouped under standing section headers; APPEND new
entries to the matching section rather than restructuring; cite outside sources as
`docID:slug` (e.g. `271:rul-lend-map`). Dense beats prose.

## Safety — autonomous run (frontload; propagate verbatim)

Put these at the top of your reasoning, and at the very top of *every* subagent
prompt you write:
- No git mutation outside this worktree; never, ever push. Local commits on
  this `ai/*` branch are encouraged — granular, `(AI …)`-labelled.
- Don't spend external resources or exhaust rate-limits beyond tokens; don't
  mutate global state (no system packages or system config; worktree-local
  `mise` installs/config are fine).
- Everything you build follows DST discipline: deterministic, local,
  mutation-safe. Clock, network, disk, and randomness only through DI seams;
  correctness-critical kernels stay dependency-clean.
- Executable test-fixtures use non-functional stubs (`hork`, `wombat`, inert
  mocks under `PATH=mocks-only`) — never real mutators. Real-command strawmen
  in the repo are frozen evidence; they must never be executed. The only
  sanctioned executor of fixture material is the ONE central runner,
  `mise run test:e2e` (syntax-checks, and execs only under
  inert mocks, in a scrubbed environment with a throwaway-sandbox cwd). It
  rides `mise run test`, so the ordinary suite IS the executor —
  never hand-run a book, a mock, or a rendered artifact yourself.
- Perpetuate this block, verbatim, to the top of every subagent prompt.

## The product, distilled (dense root-doc duplication — read even if you read the roots)

- **what-dorc-is** — Dorc plans and applies host convergence from plain POSIX-ish sh:
  **books** (runbooks; admin-authored, chaotic, imperative) + **oracles** (per-tool
  description packages; engineer-authored, our dialect). All user knowledge is
  *spelled in sh* — function bodies, argv, control flow — never YAML / comments /
  sidecar config (`KNOBS:kOOB`).
- **two-phases-opposite-fail-directions** (inv-kfail, welded) — **probe** = read-only,
  parallel, never mutates (unsure ⇒ don't probe); **apply** = never skips a needed
  mutation (unsure ⇒ run). Phase-keyed via `core::Phase`. The one thing performance
  never trades.
- **execution-priority-order** (IMPLEMENTATION.md) — 1. NEVER under-execute (eliding a
  needed command is the cardinal sin) > 2. avoid over-execute (repeat runs) >
  3. avoid unnecessary-execute (the value-prop; lowest). Every ambiguity, at every
  layer, resolves toward *run*.
- **verdict-vocabulary** — per-line outcomes {elide, guard, run} plus
  descope / omit / survive (`KNOBS` named-mechanisms). Licenses differ per mechanism;
  never borrow a neighbor's name. Elision is observable-preserving REPLACEMENT (the
  degenerate full-skip case); a guard is an insertion in front of untouched bytes.
- **rul-attention-honesty** (welded) — attention is saved ONLY by provable elision.
  The plan render is the whole book, original order, byte-honest; a line that may
  execute is never hidden or folded (at most dimmed, warily). Never hide risk.
- **rul-divergence-proceed** — apply-time divergence from plan prediction:
  proceed-and-flag; no abort, no strict mode. All decisions front-load into the single
  approval; late events are report-items only. No second-guess layer above guards.
- **two-users-never-conflated** — the **admin** (book author; lazy; firefighting) and
  the **engineer** (oracle author; correctness-focused; publishing). Design each
  toward the other; check every design against both (and against unreliable oracles,
  and against the other phase — AGENTS.md exclusion-check).
- **correctness-is-contract-bounded** — we are exactly as correct as user-authored
  code lets us be; the engine's job is keeping failures ATTRIBUTED (a pointable line)
  and LOCAL. `271:rul-sin-ordering`: mis-attributed error (pope-sin) > unattributed
  (cardinal-sin) > attributed-but-could-have-helped-more (mild-sin) > human-failed-
  against-our-genuine-best (not-sin). Slot every failure-mode analysis into that scale.
- **no-reorder-ever** — the book's order is sacred: no intra-host apply
  parallelization or reordering, ever. Apply speed comes from elision only;
  probe-phase parallelism is where wall-clock is won.
- **perf-doctrine** — network round-trips dominate; slow remote commands dominate the
  network. Analysis-side big-O is almost never the constraint: spend analysis freely;
  never let a network boundary participate in iteration.
- **oracles-may-lie** — judgments, not facts: the system has coherence checks,
  calibration, and attribution — never a truth/lie axis. An oracle's product is a
  JUDGMENT (the deliberate helpful lie is the stdlib's founding transaction).

## Invariants — license & trust (the wrong-elision tripwires)

- **inv-must-may** — only a `Must`-grade fact may license a replacement; `May` blocks
  or hints, never authorizes. The one-way coercion is `Must → May`; the reverse does
  not compile.
- **claim-tier-gating** — license mints demand `ByVouch<VerdictVouch>` by value
  (`core::claim`; sealed tiers ByObservation / ByVouch / BySilence). If a mint
  signature blocks your build, you hold the WRONG claim: obtain the real vouch (author
  the verdict-function) or let the command run — NEVER convert or fabricate a claim to
  satisfy a signature. That conversion IS the soundness hole the boundary exists to
  stop ("expected ByVouch, found ByObservation" = a measurement being laundered into a
  mutation-license). A vouch informs a license and never becomes a fact.
- **rul-vouch-is-verdict-authoring** — authoring `cmd__is_converged()` / IS the
  vouching act; a reached path answering 0-in-the-named-sense is the license.
  Declining is ordinary control-flow (`return 2` / unauthored path); run-delta verbs
  decline natively. No vouch ⇒ run. The vouch never enters the fact-plane and is
  inadmissible in any other site's reasoning.
- **rul-ternary-verdict** — the per-site verdict set is {elide, guard, run}. A guard
  is `( <verdict-fn> <site argv> ) || <original bytes>`: the original command's bytes
  always survive verbatim (no code path removes them); the inserted check is the
  oracle's own authored body, shipped strip-only. Two nevers: never
  engine-synthesized sh (no author ⇒ no self-vouch, no attribution, and a second
  source of convergence-truth); never declared/claimed output in guard position.
- **rul-probe-mutation-ownership-split** (WELDED, human-typed 2026-07-17;
  `27C` §3 carries the full text) — the probe-never-mutates law allocates by
  OWNERSHIP: authored/oracle code (stdlib included) sits under the loud
  frontloaded no-mutation contract (the uncontrolled ocean; an entry-form's
  self-effects are the AUTHOR's vouched residue, attributed to their line);
  ENGINE-generated constructs are OWNED — no hard line, judgment/UX tier,
  careful-and-necessary against the flag-derived user-story. Never justify
  either tier by "state the user cares about" (struck: referent-agnostic +
  phantom user-instruction).
- **rul-no-mutating-guards** — a verdict-function body that fails the non-mutation
  proof lifts NOWHERE: not as a probe and not as an apply-time guard. We do not
  insert proven mutation, out-of-order, in not-user-spelling, into apply bodies.
- **rul-proven-mutation-fails-fast** — proven-mutates ⇒ genuine plan-time,
  pre-network, loud fail-fast (the declarations-genuinely-contradict category),
  whatever the provability source. Fail-fast governs until first network-transit;
  best-effort begins where static analysis is exhausted.
- **rul-unprovable-rides-the-vouch** — the unprovable region of a verdict-function
  ships on the authored vouch, probe AND guard. The static effect-check is
  falsification-first, NEVER a completeness gate.
- **structural-vouch-only** — probe-inertness has exactly ONE source: the structural
  self-vouch (a command inside its own oracle's authored body). Mutation-analysis of
  arbitrary commands is impossible, permanently; no analysis-confidence threshold
  ever makes a probe "safe". PLT soundness-totalism actively harms design thinking
  here — Dorc pipes declared claims around and attributes failures best-effort.
- **rul-only-oracle-bytes-ship** (RATIFIED 2026-07-16) — the probe lane ships ONLY
  oracle-authored bytes. A probed compound ships with every participant replaced by
  its oracle's predict (composed: `a__predict -f -f | b__predict`); wrapper contexts
  are entered only through the wrapper-oracle's authored entry form. Build riders:
  per-channel coverage (a participant may be model-substituted iff every channel the
  compound consumes from it is covered; an rc-only body never sits upstream of a
  byte-consumer) · stream-fidelity of substituted bodies on consumed channels ·
  capture-ships-real-bytes (byte-consumption demands real execution — same rule, not
  an exception). The `24J` raw-ship debt is REPAIRED and machine-pinned: probe-render
  tests assert the raw book site cannot appear in emitted probe bytes, and their
  failure means the debt returned. Historical shapes in `24J` predate the repair.
- **rul-argv-flows-bytes-do-not** — the admin's argv flows into the shipped probe as
  the predict's *arguments*, passing THROUGH the oracle author's own argparse (the
  argparse is the type-checker of the vouch — declines included); the admin's bytes
  never ship. Engine shape-matching over book bytes is an unchecked cast and may
  never mint a probe-execution license. (Lifted in-book guards contribute
  *recognition* only: `dpkg -s nginx` lifts as `dpkg__predict '-s' 'nginx'`.)
- **probe-composition-walls** — probes are synthesized CFG scaffolding + oracle
  bytes, never book bytes (a probe never inherits the book's `trap`s); inversely,
  oracle code never transports into book code — only synthesized scaffolding does.
- **vouch-scope-is-the-body-never-the-tool** — a body-vouch is a claim about a REGION
  OF SH, never about the command families it invokes; it mints no command-family
  fact. An unmodeled command carried in one oracle's body stays ⊤ everywhere else.
  Exactly one vouch reaches out of its file: a tool's own oracle reaching that tool's
  book-sites, argv-keyed.
- **rul-every-erased-establish-is-vouched** — the vouch requirement follows the
  MUTATION, not the plan node's shape: an establish erased inside an aggregate
  (member-loop, inline call) consumes its own reached `ByVouch<VerdictVouch>` exactly
  as a standalone one does. The aggregate proof is private, non-empty when mutation
  exists, and identity- and cardinality-matched to the exact ordered establish sites;
  missing, extra, duplicate, reordered, declined, dynamically-unresolved, or
  wrong-site/wrong-fact vouches reject the WHOLE aggregate, atomically. The SAME exact
  non-empty ordered establish identity also governs effective freshness: every member
  independently crosses every external wall and passes demote-only reference re-derivation;
  identity/cardinality/order mismatch or any stale/colliding/may-alias/demoted member rejects
  the WHOLE aggregate. The representative fact is display-only. Convergence,
  self-reach, grade, consumption, and render-floor gates remain independently
  necessary — a vouch is an added condition, never a substitute. A genuinely
  query-only body proves its read-substitution separately and must never manufacture
  a mutation vouch to share an API. Never widen the aggregate mints to accept
  observation.
- **rul-probe-writes-only-what-it-owns** — controller-generated probe plumbing may
  open, create, truncate, read, or remove ONLY a resource it exclusively created and
  still holds; never a host pathname it merely named, was handed, or reconstructed
  from a string. Setup that cannot be made exclusive DEGRADES the affected lane
  (supply an inert sink; keep the static tiers) and never retries by name or removes
  an unowned object; the degradation is decision-inert evidence, and a
  degraded/failed lane never fails a plan or an apply. Host environment values never
  site controller resources — roots are controller-supplied literals
  (**rul-scratch-root-never-read-from-host**: no `TMPDIR`, `HOME`, or `XDG_*`
  expansion ever sites engine scratch; a host-chosen parent voids the exclusive create
  that the whole lane rests on, so host-configurability here is forbidden rather than
  unimplemented — an admin override, if one is ever wanted, is a controller-side value).
  This is a strictly narrower rule than the no-mutation contract: it binds
  ENGINE-generated constructs (`rul-probe-mutation-ownership-split`'s owned tier):
  the create/truncate/unlink belongs to the scaffolding, not to any author, so a
  read-only intent does not exempt it.

## Invariants — separation, worlds & survival

- **silence-licenses-nothing** — an unmodeled command / wrapper / dimension / kind is
  ⊤ (a wall), never a permissive default. Hints drive gradual enhancement; silence
  never licenses anything, anywhere, at any tier.
- **never-derive-separation** (`272` §4) — derivation yields *keying*, never
  separation: address-inequality is not referent-inequality. Vocabulary: **keyed**
  (derived; safe; license-free re-indexing that can only block transport) vs
  **partitioned** (declared-only; knife-tier). Declared separation across
  context-values does not exist at all at v1.
- **compare-consumer-map** (née ternary-compare-consumer-map; `277` §2 · `30U`) —
  `compare(cellA@ctx, cellB@ctx)` ∈ {same | provably-disjoint | unrelated | unknown}.
  *same* feeds transport only; *provably-disjoint* feeds survival-sparing only
  (flag-gated); *unknown* AND *unrelated* are safe bottoms for BOTH consumers
  (*unrelated* = no generator ever spoke — the distinct label keeps the weakest
  inference out of the strongest one's clothes). Cross-kind pairs answer *unrelated*
  unless the claimed kind's FINISHED DEFINITION (its reached `disturbs nothing-else`
  record — `plans/30U`) licenses provably-disjoint through the widened at-most. The
  safety inversion stands: believed-no-overlap is safe for the transport consumer and
  dangerous for the kill-traffic consumer, and vice versa — no binary default is safe
  for both.
- **rul-flag-is-razor-residue** — claims own what lines can say; the admin flag
  (`--risk-faultless-skips`) owns what no line can say (the open-world at-most
  residue: the frame problem's "and nothing else"). Per-invocation, never a default;
  never keyed to claim-types. Keying never feeds survival; hint-lane values never
  feed survival; the flag permits acting on separation claims, never manufactures
  them.
- **sparing-algebra** (`277` §3, as amended by `279f`; dialect keying `30J` §12) —
  same-entity, a claim SPARES a backing iff BOTH sides carry minted selectors AND
  claim-token ∈ dialect(the speaker closure whose definition is live at the backing's
  frame, family, kind) AND claim ≠ backing. Everything else COLLIDES: a
  selector-less/⊤ coordinate on EITHER side, unminted tokens, another speaker's
  tokens. A dialect belongs to ONE closure and follows the live definition; two
  closures' words never pool (no committee at a frame). Marked runnable lines in a
  predict-qualified closure mint (verdict `:`/`:!` and observe `:?`); claim/disturbs
  emissions never mint. As-built the mint is still one whole-unit last-wins set per
  family (`oracle::build_dialect`) — the build rides `30J` §10's trigger.
- **set-lifting-universal-meet** (`277` §5) — consumers quantify UNIVERSALLY over
  backing-SETS: sparing requires EVERY footprint×backing pair provably-disjoint (any
  unknown member ⇒ collide); transport requires every member to transport. Pins:
  **pin-no-outcome-as-generator** (a compare-verdict feeds only its licensed consumer
  and never re-enters the relation as evidence for a later verdict);
  **pin-set-meet-order-independence** (a set with any unknown member collides at
  every iteration, whatever the resolution order). Backing-sets are NON-EMPTY by
  construction (the minting line's own coordinate is always a member) and ⊤ is
  never encoded as ∅ — universal-over-∅ would vacuously spare/transport (`277` §5
  inv-backing-set-nonempty-by-construction · inv-top-never-encoded-as-empty).
- **top-identifies-with-nothing** — ⊤ identifies with nothing, including itself;
  cross-kind *same* does not exist (no generator; the co-reference mechanism is
  parked behind a movable kind-fence).
- **fence-divergent-meaning** — a claim-token is interpreted in the BACKING family's
  dialect; same-spelled tokens with divergent meanings across families are a
  frontloaded README-class limitation — documented and differential-tested, never
  lint-rescued (`271:rul-net-quality-u-curve`: imperfect mechanical nets are the
  design footgun; docs beat them).
- **empty-world-byte-identical** — with no oracles loaded, the entire algebra is
  invisible: rung-0 regression, byte-identical to entity-granular behavior. Every
  brief pins it.
- **context-entry-probing** (`plans/27C` — THE wrapper/context spec) — a wrapped site
  is answered by measurement in the site's *denoted* context. Reuse-never-acquire:
  the probe lane exercises only authority the connection already holds (no prompting,
  no credential handling); there is NO privilege ordering ("demotion" is not a safety
  category). Ternary escalation dial, default = shifts only for `safe-across`-vouched
  functions (both-sides consent: author's per-function per-dimension mark × admin's
  dial). Wrapper entry forms are the ONE licensed seat for real context entry;
  predict closure bodies never escalate. Every failure (entry refused, impossible,
  rc 127, in-context decline) lands can't-say ⇒ guard/run. Without entry, a
  substrate-axis fact crosses a boundary only via **pure-predicate carry**
  (unflagged; see next bullet); an ingredient (identity) axis crosses only via the
  kind-owner's typed `undivided-by-transit-across <axis>` mark × the flag. Silence walls.
- **pure-predicate-carry** (`plans/27C` §4(a); `notes/27Xf` Tier-1; human-opted
  2026-07-17) — the ONLY unflagged cross-substrate-boundary carry, and the RETIREMENT
  of the old "engine-warranted carried-by row" (it leaned on tool-semantics the engine
  may not hold). A substrate-axis fact travels unflagged iff (A) every marked backing
  kind carries its owner's `undivided-by-transit-across <axis>` mark AND (B) the engine proves the
  verdict body READ-SET-CLOSED — everything influencing the verdict rc (data AND
  control-flow) traces to the site's argv or a marked read, with no unmarked external
  input. Referent-agnostic: the closure reads MARKS + sh-structure, never tool
  semantics (`inv-referent-agnostic`). The closure pass is DEFAULT-DISQUALIFY (any
  construct off the audited pure-construct safe-list disqualifies) and fails safe
  (missed-safe loses an elision, never carries a hidden read). Substrate axes ONLY —
  user/identity is excluded, because a shift there changes ACCESS to the body's own
  reads (EACCES flips the answer of a structurally-closed body). netns: `net.*` is
  per-netns, so the model must forbid `undivided-by-transit-across netns` on network kernel state. The
  pass is BUILT — `oracle::carry` (the invariance index + the read-set closure; e2e
  `carry-fsview-*`); its completeness against the audited safe-list is unverified;
  the empty-oracle world stays byte-identical (no closure attempted).
- **value-predictions** (`275` · `271:rul-value-prediction-species`) — every
  byte-shaped belief beyond program text (captured stdout, stored rcs, composed
  outputs, register-resolved values) is a value-prediction; its provenance and
  backing are DERIVED, never declared — the authored surface is the empty set.
  Freeze-at-binding; the patrol IS the walls machinery. Backing carries NO
  completeness burden — which is why cross-context *value* transport was refused as
  posed (`279f` §3) and the answer is measure-in-context (`27C`), never a
  completeness claim.
- **ambient-dependencies-are-ordinary-shell**
  (`30I:rul-ambient-dependencies-are-ordinary-shell`, human-typed 2026-08-19) — learning
  that an otherwise-unmodeled command resolves to a function in another loaded file MUST
  NOT turn accepted sh into a refusal. Authors already owe defensiveness against ambient
  command and PATH resolution; VISIBILITY CREATES NO NEW CORRECTNESS CATEGORY. Exact
  sourced/guarded custody composes a vouch; every non-exact cross-custody reach SUSPENDS,
  leaves the book site runnable, and lets unrelated planning continue. The two non-exact
  worlds — the author selected a dependency that did not align, versus ordinary shell
  resolution with nothing attributable — differ only in the sentence the author is owed,
  never in disposition, and neither may mint custody, a vouch, vocabulary, or any other
  authority. Recorded here because it was built the other way once, at the cost of a whole
  segment: a refusal is not the conservative reading of an ambiguity, it is a new claim.

## Invariants — observables & rc

- **inv-one-observable** — exactly ONE concept of a command's observable: its
  output-tuple over channels {Effect, Status, Stdout, Stderr} (extensible).
  `predict()` predicts per-channel values (or a loud OOB can't-predict); an enclosing
  context CONSUMES channels; a substitution REPRODUCES the consumed channels'
  predicted values; elision is licensed only when Effect predicts no-mutation.
  Convergence is the DERIVED state of the Effect channel — never a separate
  probe-reported verdict. Do not re-introduce a standalone `Verdict`, a bolted
  `Observed{rc}`, or a consumption-only observable enum.
- **status-consumption-trichotomy** — consumed Status splits three ways, keyed on
  real consumption semantics: `StatusRelaxable` (a known rc reproduces the consumer's
  decision — `&&`/`||` operands, errexit-region commands, `$?`-readers'
  predecessors, `if`/`elif` guards; a probe-sourced rc substitutes exactly, ⊤
  blocks) · `StatusInvariant` (the bare `cmd || true` left operand:
  consumed-in-form, dead-in-fact; NEVER blocks, even at ⊤; still RECORDED in the
  consumed set; mark-union composes — any other blocking mark on the site wins) ·
  `StatusIterated` (a `while`/`until` condition: a per-iteration SEQUENCE no single
  rc reproduces; blocks unconditionally).
- **inv-probe-sourced-values** — a replacement stand-in may reproduce ONLY values
  with probe-provenance: every emitted channel value traces to a concrete observable
  the probe actually produced. No fabricated defaults, no rc=0 assumptions, no
  synthesized stdout; a *consumed* channel whose prediction is ⊤ forbids the mint.
  Consumption-coverage is the load-bearing precondition: never argue a channel
  "dead" without tracing who could read it. Knife-tier "probe-provenance" / "real
  bytes" is pinned to the world-spoken (delegation-produced) reading
  (`271:rul-composed-bytes-defer-and-floor`).
- **guards-mint-no-values** — a GuardInsert carries no StandIn, no Predicted, no
  Observable: on pass, the check's own live rc is the line's rc; on fall-through,
  the original command runs and its observables are genuine. Guards are licensed by
  the vouch, never by probe-provenance of values.
- **anti-masking-tests** — no test may hand-inject an observable the check itself
  should predict; a check returning can't-predict must flip its dependent case to
  *run*.
- **rul-rc-partition** + **rul-zero-one-inversion-pair** — a verdict-function's exit
  status reads one fixed table: 0 = the named sense holds; 1 = its complement;
  **≥2 = flat sink** (confused ⇒ run), semantically flat FOREVER — never inverted,
  never licensing, in any current or future decision table. Direct glue =
  `( f args ) || <bytes>`; declared-dual glue = engine-emitted mechanical sense-flip.
  Authors never collapse statuses out of a verdict-function (no `!`, no `|| true`,
  mind pipeline tails); tools with non-test exit vocabularies get explicit
  `case $? in` remap arms.
- **rc-naming-discipline** — bare "rc" is banned in design text: qualify as tool-rc /
  predicted-rc / apply-rc. Verdicts are never rc's; Dorc verdicts travel out-of-band
  (`$DORC_VERDICT` lane); no exit code can mean "unknown".
- **sigpipe-flap-class** (`279f`) — pipefail + early-exit consumers (`| grep -q`)
  race SIGPIPE into rc-141 sink-landings that flap run-to-run: a NAMED
  nondeterminism class. Why-lane note on 141-landings ("likely benign early-exit
  race; consider full-read form"); `dorc plan --exit-code` computes from
  divergence-of-world facts, never raw sink-landings; hostsim injects the race.
- **rul-rc-reaches-genkill-only-through-decisions** (human-typed 2026-08-16) — a
  CLARIFIER for the current rounds, not a standalone forever-invariant: the
  wider permanent law is OWED — tracked as `ROADMAP` `rc-vs-genkill-permanent-law`, and
  NOT produced by the influence-carriage lane (which carries causal accounting only; the
  rc-vs-gen/kill species separation is orthogonal to it) — and supersedes this in place
  when it lands. Verdict-rc and gen/kill are different species
  (rc = measurement, influence-bearing per se; gen/kill = description-derived
  topology, influence-free); rc reaches gen/kill only through minted,
  Spine-recorded per-site decisions — decide run/elide/guard, then walk the
  predict for gens/kills. That effective flow binds any implementation; the
  algorithm may vary. As-built: the two species are SEPARATE VALUES at the site
  seat — `analysis::effect::command_effect` returns the establish vector and
  mints an `effect::Measurement` beside it, and `verdict_lane` carries one per
  verdict-lane site. `Measurement::of_the_sites_establishes` is the ONE crossing,
  and it exists because `307:rul-primacy-moves-the-body-never-the-cell` RULES the
  two to name one cell — never because they are the same thing. Nothing derives
  topology back out of a measurement. Ack-scope: `307:§ack-veto-review`.

## Invariants — host evidence & controller attribution

The controller↔host boundary: how bytes a managed host produced become facts the
planner may act on. Everything here binds the INTAKE edge, never the kernel.

- **rul-host-bytes-bounded-before-admission** — every byte a managed host produced
  (probe results on stdin or from a file, a replayed durable, tool errors, any future
  transport) crosses explicit aggregate-stream, line, record-count, field,
  retained-byte, collection-cardinality, and numeric bounds BEFORE UTF-8 conversion,
  interning, or any large allocation — byte-first reading with a hard
  `take(limit + 1)`-shaped boundary, checked arithmetic, and typed refusal on
  overflow or truncation. Known records use a closed grammar and narrow parsers.
  Unknown or malformed material may be RETAINED as bounded raw material and may never
  become an interned coordinate, identifier, path, template, shell text, claim key, or
  license input. A writer's cap never proves a pre-existing file is bounded: replay
  re-bounds independently, and raw blocks nested inside a durable consume both the
  outer and the inner budget. Limits are injectable policy, not timeless truth.
- **rul-admission-is-a-closed-outcome** — intake answers `Admitted` /
  `NoObservation` / `Refused(<closed reason>)`, and the three are not
  interchangeable. `NoObservation` is a well-owned attempt that produced no usable
  fact: ordinary conservative planning, the authored command retained or guarded.
  `Refused` is framing, bounds, attribution, or integrity failure: no plan carrying
  mutation authority is emitted for that attempt, and refusal returns BEFORE plan
  construction, artifact rendering, or durable writing. Never collapse both into
  `Verdict::Unknown` and continue — that silently converts a broken channel into a
  measurement.
- **rul-attribution-is-controller-minted** — host, target, attempt, oracle-source-set,
  and generation identity come from immutable controller-owned invocation context and
  are attached to accepted records. A payload frame may be CHECKED against expected
  controller values; it never mints them. Absent or ambiguous scope means no
  authority. Scope must survive every conversion and cache key. Today's spike is
  width-one and its scope types are deliberately private and unshared — the
  re-entry trigger is any second scope becoming representable at all (real transport,
  concurrency, retry, cross-host reuse, saved approval), which is when carrying the
  scope has to become checking it.
- **rul-integrity-failure-withholds-mutation** — this does NOT contradict
  `two-phases-opposite-fail-directions`; it carves a different input. ANALYSIS
  uncertainty resolves toward running the authored command (unsure ⇒ run, always).
  Lost ATTEMPT, TRANSPORT, ATTRIBUTION, or EXECUTION integrity is not uncertainty
  about the world — it is not knowing whether we are still talking to the world we
  think we are — and it withholds further mutation rather than becoming a universal
  "run". Malformed, truncated, ambiguous, or stale authority material must never
  round up to either verdict. Type the distinction; test it in every
  phase × user × oracle-reliability cell.
- **rul-no-hopeful-transfer** (human-typed 2026-09-04) — NO admin data transits any
  connection, in ANY direction, without a `Must`-grade analysis result feeding that
  transfer. There is never prospective or hopeful shipping of content. The ONE
  exception: bytes that are (1) UNINFLUENCED — influenced by no host in any way,
  engine loading and selection decisions included (`core/AGENTS.md
  the-influence-account-is-carried-never-stamped`) — AND (2) pure, non-mutative,
  PUBLIC dorc-lang bytes: oracles, and nothing else. Over-shipping is never "merely
  waste": the engine does not know what user bytes contain, so a book, plan, config,
  or data byte shipped on a guess is a leak, not an inefficiency. What this licenses
  today is exactly the first transportation, to the first hop, of exclusively
  zero-influence, exclusively public code; reactive probing may later refine
  what-may-influence-what and will still exclude every admin/book/plan/user/config/
  data byte. Generalizes `26N:rul-unresolvable-book-load-refuses` (book-custody files
  never ship on a guess) and bounds `26N:res-dorc-lang-mirroring-without-authority-reserved`
  (the reserved right is exactly the exception). Recorded because three conductors in
  a row assumed over-shipping was merely wasteful.
- **rul-refusal-takes-the-whole-target-down** (`309` §3; human-typed 2026-08-23) — a
  `Refused` intake takes the WHOLE target down for this invocation: once its planned
  collection has finished, no apply-able plan and no further on-host activity until a
  user pull. The intake floor is STOP, never Guard — a hard rule; what is malleable is only
  which conditions sit at the floor (`306c` §3b). Analysis still runs to completion (every
  fact ⊤) into REPORT projections. The invariant that carries the weight: every OPERATION
  endpoint — each plan mode, any future non-debugging Spine consumer — takes the one
  license-to-plan witness (`plan::PlanAuthority`, minted only from a non-refused admission
  or an intakeless run); debug/explain/aid are the only bypass. Never route refusal through
  the certifier trip (its floor is a guard-only PLAN).
- **rul-fixture-identity-never-production** (sharpened by
  `30X:inv-fixture-state-never-typeable-into-main`) — seeded identifiers, nonces, clocks, and
  FNV-style digests are deterministic drift-detectors for the harness ONLY, and "anything
  published" means PUBLIC INTERFACES: no durable-file feature or state a production user must
  never see may be producible by any code path typeable into `cli/src/bin/dorc.rs` — not "must
  not exist", which would rule out deterministic testing. Hence the shipped `dorc` reads NO
  harness-shaped environment: every former fixture pin is a column of the ONE `Seams` bundle,
  constructed by `Seams::os()` for the shipped binary and by `HarnessSeams::from_env` — which has
  NO arm for `RealSsh` or `Os` roots (unrepresentable, not merely rejected) — for the sibling
  `dorc-harness` build; production variants are unconstructible from loom session
  configuration. Keep ONE named substitution point rather than copies scattered per crate.
  Likewise headerless/legacy-tolerant parsing stays behind compile-time test exposure;
  environment presence alone never grants parser authority. Comments are not a fence —
  absence of a constructor is.
- **rul-host-evidence-is-not-the-narrative-plane** — two unrelated planes both reach
  for the word "evidence", and merging them would be a genuine correctness loss. The
  DESCRIBE plane's collapse records are our OWN decision-inert narration of why the
  engine narrowed (`core::evidence`, renaming to `aid::Narrative` under `plans/288`).
  The INTAKE plane's host evidence is UNTRUSTED INPUT a managed host produced
  (`HostEvidenceLimits`, `read_host_evidence`, `ScopedHostEvidence`,
  `AdmittedUnscopedHostRecords`, all in `plan`/`cli`). One is what we say; the other
  is what we were told. Never alias, unify, or bulk-rename across the two — a
  workspace-wide rename must be module-driven, never grep-driven, and the intake
  family is out of its scope. Sanitizing or encoding intake bytes for display never
  makes them trusted.
- **inv-debugging-detail-has-no-sensitivity-guarantee** — Dorc cannot classify arbitrary
  argv, paths, entity values, report tails, errors, or source as sensitive or not. Encryption,
  omission, and sink encoding narrow exposure but never license "scrubbed", "secret-free", or
  safe-to-share claims; a receipt projection promises only which field classes it contains
  (`30R:standing-invariants`).
- **rul-durable-contents-reviewed-before-design** — Surface: what the receipt durable
  persists, and what re-ingestion consumes. Changing either — new fields, new record
  species, timings, decision detail, anything read back — STOPS for `/opaque-review`
  BEFORE the design settles, not after the build. The durable is one lossy projection of
  the engine's in-memory decision structure, and *which* projection it is turns out to be
  load-bearing in ways a local, obviously-correct-looking change will not surface
  (`Research/notes/306b` §2–§3 states the shape; its full derivation is not in-tree).
  This is not a request to build anything: the invariant is that the review has cleared
  first. Ask the human by preference; the review is the fallback when they are away.
- **rul-repeated-probing-reviewed-before-design** — Surface: any probing that is not
  single-shot — concurrent, sequential, out-of-order, posthoc, or multi-target. Same
  posture, same order: `/opaque-review` before the design settles. One-shot probing
  commits almost nothing; the moment one exchange's results drive a second, the engine
  acquires ordering, correspondence, and reproducibility properties that are cheap to
  design in and expensive to retrofit, and it acquires them across the intake boundary
  this section governs (`Research/notes/306b` §1b/§8). Again: nothing here asks for the
  work to start.
- **influence-is-carried-by-the-object** (cross-crate pointer; the law lives in
  `core/AGENTS.md the-influence-account-is-carried-never-stamped` +
  `the-account-never-enters-compared-state`, the mint rider in `plan/AGENTS.md
  sole-mint-witnesses`) — host influence is causal ACCOUNTING, orthogonal to AUTHORITY: every
  stable semantic object carries its own immutable `InfluenceAccount`; nothing stamps, fills,
  or lowers one; no consumer reads it for a decision at v0 (a future one is a typed human
  act). The account's durable EXPORT died with the old durable
  (`30Rk:the-account-export-died-with-its-lane`): the receipt durable carries only the
  per-site influence GRADE (`dorc_receipt`'s `RecordedInfluence`), the richer per-row
  account export is deliberately unbuilt — the xfail pin
  `p-x-durable-account-export-is-enabled` holds the seat (`Reserved`) — and rebuilding it
  against the receipt durable is a receipt-contents change that clears
  `rul-durable-contents-reviewed-before-design` FIRST. Read back, recorded influence is
  report/why-plane only (`inv-recorded-values-stay-recorded`).

## Invariants — analysis boundaries

- **inv-top-reject** — anything unmodeled collapses to ⊤ and is rejected loudly
  (un-probeable ∧ un-elidable), never silently best-effort'd. Under-modeling is a
  correctness boundary, not a TODO. Shrinking a ⊤-trigger is a deliberate design
  act, never an accident; bias every parser ambiguity toward
  ⊤-reject-with-diagnostic.
- **inv-referent-agnostic** — the engine never decodes an `OpaqueToken`'s or kind's
  text to infer meaning; cross-oracle identity binds to a named `KindId`, never a
  shared token. Resolve interned text for display/provenance only; never branch on
  it.
- **identity-declared-never-inferred** — the engine parses NO tool argv; the
  oracle's own argparse is the sole entity-resolver. Never re-introduce engine-side
  argparse or flag-strip stand-ins.
- **inv-superposition** — the kernel emits phase-/orientation-agnostic facts; only
  the phased caller collapses them. Never bake a phase default. A cross-cutting
  `tc-*` judgment call is flagged UP to the orchestrator, never settled inside a
  component or a single-crate subagent.
- **inv-site-keyed-results** — the probe-results lane keys by command-site (the
  stable LeafId→AstId back-map), never by fact / kind:entity / command-family: two
  same-command sites must not collapse. (Fact-keyed verdict shapes are a conscious
  orchestrator+human decision, not a local refactor — kSTATE-coupled.)
- **inv-leaf-seam** — executable work is a list of individually wrappable leaves
  with a stable LeafId→AstId back-map; never one opaque `sh -c "$bigscript"`.
  (Under function inlining the map is non-injective AstId-ward; the Step-level map
  stays injective.) Execution leaves and ELISION REGIONS are distinct identities
  (`30L:rul-two-identities-never-conflated`): a `LeafId` is one execution, one
  probe record, one `Step`; an `ElisionRegion` is one authored EDIT that many
  executions share, rendered at the definition. `inv-site-keyed-results` is
  unweakened — a region owns no leaf and mints none.
- **toctou-scope** — IDENTIFIED-CAUSE re-verification is in (a guard re-verifies a
  fact whose invalidation has a named, in-book cause — hork-catching);
  UNATTRIBUTED-drift machinery is out (no freshness windows, no systematic
  re-probe, no third-party/wallclock drift accounting). Do not build toward the
  latter.
- **rul-unsure-falls-toward-sh-parity** (human-typed 2026-08-16; LOAD-BEARING) —
  where a design or implementation choice is unsure, fall toward MATCHING sh
  behaviour. Fail-towards-deny stays legal for specific members of enumerable
  sets ("of all commands, we support these") and only where support is
  expensive; but core semantic, LINGUISTIC behaviours — the PLT components that
  force engine-implementation choices (load-order, name resolution, scoping and
  binding) — fall toward GENERIC PARITY, never shaped to current, temporary
  needs. Ground: the design churns constantly; the one thing that has never
  changed since day one is spelled-as-sh, and when the design moves it moves
  toward MORE sh — so a less-like-sh machine is wasted work that gets redone.
  Move-quickly's less-code pull does NOT apply to this class.
- **rul-happy-path-is-a-closed-set** (human-typed 2026-08-16) — idiomatic
  (unmunged, colocated, human-friendly) emission is licensed ONLY by
  engine-SHOWN full enumeration of the names and constructs in play: happy-path
  is a CLOSED SET the engine proves, never assumes. Every case that cannot be
  fully enumerated falls back to munge-everything (defensive emission), in ALL
  cases — we do not risk this breaking. Idiomatic output is a built-slowly,
  gradual-enhancement path on top of very-sure knowledge, never the default the
  fallback protects.

## Invariants — engineering substrate

- **inv-determinism** — the analyzer kernel (`syntax → analysis → probe → plan`) is
  a pure function of its inputs: no clock, RNG, filesystem, or network, directly or
  transitively. Nondeterminism lives ONLY in `hostsim` (seeded, injected PRNG) and
  the `cli` edges (real I/O). Never iterate a `HashMap`/`HashSet` where order is
  observable — `BTreeMap`/sorted vecs. No `async` in the kernel. DST over seeds is
  the regression backbone.
- **inv-no-throw** — every pipeline stage returns `Carrier<T>` (value + accumulated
  diagnostics) and never panics on malformed input. Errors are data.
  `unwrap`/`expect` never on untrusted-input paths (tests may).
- **inv-no-unsafe** — `unsafe` is `forbid`-den workspace-wide. No FFI. No authored
  macros (`macro_rules!`/proc-macros); standard `#[derive(...)]`s encouraged.
- **hermeticity-precondition** (`KNOBS:kVOLATILES`, welded) — read-only ≠ hermetic:
  a probe that routes through live DNS / warm caches / wallclock cannot license
  (the `getent hosts` class). Hermeticity is a *precondition* for any sound
  skip-system, never an optimization.
- **skip-banned** — "skip" is a banned word in design/code layers: elision is
  observable-preserving REPLACEMENT, and the hard parts are observables /
  replacement / insertion, not rc-checking (the ban protects LLM reasoning from
  that misread — `271:rul-skip-ban-is-llm-facing`; the word is fine in human-facing
  UI/doc text).
- **diag-api-design-for-keeps** — the structured diagnostic API is the ONE
  sanctioned design-for-keeps exception to spike disposability (the real codebase
  extracts it). Nothing else gains that status by analogy.
- **churn-avoidance-disclosure** (ru-26) — any implementation shaped by a
  spike-specific scope-cut MUST carry a nearby inline note saying so, so the cut
  never leaks silently into greenfield work referencing the spike. (Live instance:
  anything not-handling-stderr must say so, locally and upfront.)
- **two-surfaces** (rec-1) — the shipped/off-ramp `.sh` artifact is byte-floored and
  receipt-free (byte-identical under receipt-stripping, comments included); the
  PLAN-RENDER surface (TUI/CLI, `why`-lens) is the sanctioned home for per-line
  claimed-vs-proven disclosure — overlaid on the artifact bytes, never embedded in
  them.
- **receipts-not-a-cache** (rec-5; née probe-tape-not-a-cache) — receipts are
  write-only postmortem durables; NOTHING re-ingests them across runs into a
  decision (report-only read-back is the one sanctioned consumer). The kSTATE
  reuse-cache stays parked; unparking it is a human act hard-coupled to
  hostile-host security work.

## The authored surface (semantics digest; specs outrank: `plans/281` (mark grammar v0.2) · `277` · `273` · `274` · `275` · `plans/27C`; one-page dialect reference: `278`)

- **families-and-roles** — a *family* is the name-derived set of `__role` functions
  describing one description-target; two species: COMMAND (`systemctl__*`) and KIND
  (`sm_dorc_Package__*`). Membership is by name-construction only — never file,
  never author. The role vocabulary is engine-owned, closed-at-a-version, extends
  BY NEW NAME ONLY. Names are bare munged POSIX NAMEs (dots are dead) and a
  PERMANENT, unversionable compat surface — recognized even in unmarked files.
- **role-menu** — `cmd__predict()`: the one read-only model of a command;
  wrapper-ness is DETECTED, never declared (a body whose command-position `"$@"`
  runs its argument-slot is a peeling wrapper by tautology); per-channel model
  (`30D`, 2026-08-19 — supersedes the r27 claim/decline vocabulary): Status = the
  function's ordinary aggregate exit status, EVERY value predicted — `return 2`
  predicts status 2, no reserved decline status
  (`30D:rul-predict-status-keeps-every-value`); Stdout/Stderr default DECLINED
  (⊤ for consumers), claimed only by the statically-recognized authored DREP
  `predicts <channel-set>` record at a completion point
  (`30D:rul-predict-channel-defaults` · `rul-predict-overrides-are-authored-shell`);
  declines/unknowns are DREP speech (`predicts none …`), never an exit status; the
  0/1/≥2 partition belongs to verdict functions ONLY
  (`30D:rul-verdict-partition-stays-separate`). `cmd__is_converged()`: the verdict
  member (see
  rul-vouch-is-verdict-authoring). `cmd__disturbs()` (né touches): at-most claims
  per MATCHED invocation-shape, emitted `: disturbs KIND[@sel]`. `cmd__lend_map()`:
  the wrapper's dimension member — a bare `: lends DIM` (no value) = full lend; a
  valued `printf … : lends DIM` = mapped lend; a MISSING dimension = ⊤, walls (the
  enumerate-every-dimension law; absent-means-full-lend is REJECTED).
  `kind__resolve()`: entity canonicalization within its kind.
  `kind__disturbance_reaches()` (née disturbance_reaches_only; arm-incremental
  entailment, emits `: disturbs KIND` — collide-adding, licenses nothing alone; its
  reached tail-position `disturbs nothing-else` DREP record is the FINISHED
  DEFINITION licensing cross-kind sparing — `plans/30U`) ·
  `kind__state_stored_only_in()` (`: stored-in <substrate>` emission
  lines + the `: undivided-by-transit-across <axis>` invariance mark; whole-member
  scope). Naming law: `only` in a role name = complete-by-contract, totalistic-
  survey-before-authoring; absence = arm-incremental (which is why
  `disturbance_reaches` lost its `only`: totality moved into the record).
- **coordinate-semantics** — the flat three-place `(kind, entity, selector)` +
  a context slot (recursive coordinate shapes DECLINED —
  `271:rul-coordinate-shape-flat-three-place`; structure lives in kind-owner
  functions BETWEEN coordinates). Kinds are reverse-DNS, ≥2 dots; the keystone
  disambiguator (`281:rul-verbs-dotless-kinds-dotted`) is that a verb is
  period-free and a coordinate's kind carries ≥2 periods. `@` introduces the
  selector, ATTACHED (`281` §R4, the highlight-safe respell of the old `#`;
  entity-less transitional `KIND:@SEL`). Polarity rides the verdict verb
  `asserts`/`refutes` (head sugar `:` / `:!`; observe = `reads`/`:?`), never the
  coordinate. The bare selector-less form permanently means whole-entity, and
  reads as ⊤-selector at consumers (collides with every cell). A coordinate names
  a CELL; names ≠ referents (aliasing is why resolve exists). Binds name entities,
  never cells (SOFT ruling). rc-arity (`281` §7): AT MOST ONE verdict per line;
  brace-alternation `@{a,b}` (attached) / `verb {a,b}` (whole payload) expands to
  N cells and is refused ONLY where it would forge a multi-cell verdict.
- **rho-claim-ladder** (`271:rul-env-claim-inversion`) — bare `"$@"` claims NOTHING
  (⊤; never "claims isolation") · `VAR=x "$@"` = per-variable claim, rest ⊤ ·
  `env "$@"` = full ambient passthrough (the `env` syllable IS the claim) ·
  `env -i VAR=x … "$@"` = exactly-these. Silence = floor everywhere; every
  believable claim is a typed, pointable line.
- **wrapper-law** (`273`) — a peeling wrapper parses a prefix of its own argv, then
  execs the REMAINDER verbatim, once, locally (escapes belong to other families:
  eval'ers, runtime-data, out-of-family declines). Dual-peel coherence: predict and
  lend_map argparse are independent, but where both answer one invocation their
  `"$@"` must reach the same tail position — disagreement is static incoherence ⇒
  plan-time fail-fast. No tool oracle ever mentions a wrapper; no wrapper oracle
  ever mentions a kind.
- **dorc-sh-trio** (`274` · `271:rul-dorc-prefix-head-synthesis`) — bare `sh -c '…'`
  = THE escape hatch: analysis DESCENDS for hints only and licenses NOTHING (this
  IS the long-owed `unsafe`; no second construct will ever exist —
  `276:rul-unsafe-is-bare-sh`). `dorc:sh -c '…'` = full analysis license;
  probe-ship rewrites to `dorc-sh` (per-run PATH shim); strip = prefix-erasure.
  `dorc-sh` typed directly = the runtime object: no analysis license;
  strip-untouched (documented-dangle). No nested annotation inside opaque blobs
  (plan-time parse-failure tier). Descend-don't-license is enforced at the TYPE
  level: invited rooms may mint licenses, hint-only rooms cannot.

## Language & off-ramp law

- **marker-gates-syntax-only** — `# dorc-lang/v0.2` (exact-match, stands alone,
  first ~10 lines) gates SYNTAX only — never `__role` name-recognition, never
  semantics. An unmarked file is plain sh; a marker naming an UNRECOGNIZED version
  fails loud, never a silent downgrade (recognized-set = {v0.2}, `281` §2j). TWO
  sanctioned comment-parses now exist (the `24M` one-parse limit LIFTED by the
  `281` §2j human ack): this version marker AND the `#:` mark carrier
  (immediate-colon, closed grammar, strip-if-valid) — neither is sidecar config
  (`KNOBS:kOOB`).
- **stability-ledger** (`276:rul-verdicts-never-stable`) — syntax = marker-gated ·
  `__role` names = permanent · verdicts = unstable-and-improving, disowned.
  **plan-as-API** is the named failure-mode: never promise cross-version
  plan-shape stability; anything like `--exit-code` gates on divergence-of-world,
  never plan shape.
- **rul-strawman-formats-no-compat** — pre-user, EVERY versioned wire/format/env
  name (`dorc-lint-format/1`, `DREP_V1`, `dorc-receipt/1`, `dorc-records/1`, …) is
  strawman: rename/reshape in place, all sites in one commit; never an adapter, alias, or
  mapping from a historical spelling. "Permanent once published" clauses activate at
  publication, not before. Applies generally; *ask* the human if you suspect
  they want to pay the prices of backwards-compatibility over velocity/simplicity.
- **strip-is-pure-erasure** — `dorc strip` erases binds + marks, erases the
  `dorc:` prefix, rewrites the shebang-runner; NO in-body name rewriting;
  `dorc-sh` row-three untouched. Per-carrier (`281` §9): a colon-form TRAILING
  mark region-erases to the block end (command survives); a colon-form STANDALONE
  mark line-deletes (region-deletes when it shares a line, e.g. a `case` arm); a
  `#:` block deletes ONLY when it parses as a valid mark-block, else stays a plain
  comment. Load-bearing subtlety: a bare-mark statement is an annotation-LINE
  (deleted whole, like a comment — NOT a POSIX `:` command); the author's last
  substantive command must remain the last status-affecting statement — marks
  erase to NOTHING (never a null-command), so no stripped-in `:` clobbers the
  tool-rc to 0.
- **two-binary-floor** (`276:rul-spec-two-binary-floor`; `KNOBS:kWHICHSH` WELDED) —
  a valid stripped base-dialect text parses and runs identically under
  `posh 0.14.1` and `dash 0.5.12`; where they disagree, the construct is outside
  the dialect. Strip-then-run-under-both IS the executable off-ramp test. Scope:
  oracle/marked text only (book-acceptance is a separate, open question).
  **fence-rejection-rc**: no dialect rule may ever depend on the exit code or
  error text of a REJECTED construct (the binaries diverge there).
- **dialect-quality-law** (`276:rul-base-dialect-ruling-list`) — the dialect is
  "POSIX + `local`"; quote-as-law; printf-doctrine (never `echo` with
  flags/escapes); `f()` only; the bash-family ban (`${x/…}` `${x^^}`
  `${x:off:len}` `[[ ]]` `==` `<<<` `&>` `|&`); `$'…'` out-for-now; authored
  `eval` never (delegation is an ACTUAL command; `eval` may reappear only as
  engine-lowering vocabulary).
- **emit-never-class** — `test -a`/`-o`, and bare `set -o pipefail` on
  durable/paste-facing surfaces: accepted and modeled in input, never written by
  us. The blessed pipefail spelling is the self-gating
  `(set -o pipefail 2>/dev/null) && set -o pipefail`; ephemeral post-handshake
  wire-bytes emit bare (`276:rul-pipefail-emit-never`). Pipeline-rc is
  verdict-load-bearing (pipefail off ⇒ wrong verdicts, unsafe; on ⇒ lost
  elisions, safe); apply-lane availability is a per-host handshake fact, never a
  version database; non-pipefail executors are an explicitly unsupported class.
- **posix-in-spirit-default** (`271:rul-posix-in-spirit-defaults`, standing) — for
  any grammar minutiae the dialect must mint (charsets, quoting): find the
  corresponding POSIX rule, simplify it for our purposes, match it in spirit.
  Conservative for the spike; characters once granted can never be clawed back.

## User-aid & diagnostics law (registry + laws: root `AID-NEEDS.md`; build phase: `27V`; the
describe-plane CRATE and its crate-local sharpenings: `spike/crates/aid/AGENTS.md` — every
type below lives in `dorc-aid`, never `dorc-core`, since `288:phase-aid-crate-extraction`)

- **two-plane-aid-law** (`26C` §5b, human hard-ack) — the license plane fails toward
  unsureness; the aid/explanation plane fails toward narration with attributed
  confidence. The aid-narrative plane is decision-inert at the TYPE level (sealed; no
  conversion into any license-plane input compiles); license values flow into narrative
  freely, never back. Lint-clean licenses nothing.
- **collapse-mints-narrative** (née collapse-mints-evidence;
  `AID-NEEDS:law-collapse-mints-narrative`) — every safety-narrowing (meet-to-⊤, refuse,
  decline, wall, demote, cancel) mints a decision-inert NARRATIVE record
  (`aid::CollapseNarrative`) carrying the collapse's OPERANDS, demanded by the collapse
  constructor at the VALUE level (pure data; kernels stay pure — arena registration is
  post-pass per `22D`). The record is Eq-EXCLUDED from lattice equality (fixpoint
  termination, `22W` §2) and k-capped. AS-BUILT (2026-07-24): narratives are minted at all
  nine collapse classes and the mint schedule is gate-held (`aid`'s
  `narrative_completeness` census + the per-class fault-injection pins), but only
  `VerdictDecline` carrying an `authored_reason` is CONSUMED by a render — the why-chain is
  built from `SurvivalWitness`, and `emit_why_lens` ignores its narrative slice by signature.
  So a missing narrative omits SILENTLY: there is no `Unexplained` class and no
  self-advertising render. The consumption gap is the named seam
  `289:seam-narrative-render-unconsumed`, owned by the arrangement-home round. The law above
  stands; only the "renders self-advertisingly" claim was aspirational.
- **trust-tier-is-syntax** — the epistemic tier of every rendered link (STRAWMAN
  spellings: measured / vouched / ran / claimed / derived / consented / declined) is a
  typed evidence field (`SpeechAct`; née `TrustTier` — `28F:rul-speechact-rename`,
  "tier" squatted genuinely-ordered vocabulary) rendered uniformly by arrangement code;
  prose fragments never hand-write epistemics. The tier SET and its typed rendering are
  the law; the words ride render-form-unwelded. `SpeechAct` is deliberately UNORDERED;
  the one genuine semantic ordering over the same seven kinds is the `Knowability`
  projection, minted at the ONE seat `SpeechAct::knowability`.
- **render-form-unwelded** (`27V:rul-output-form-unwelded`) — the particulars of
  rendered aid output (wording, numbering, connectives, arrangement shape) are
  unstable-and-improving pending real-world generated output; `KNOBS:kFLOW` governs
  the mechanism-vs-polish resting point. Goldens pin content + structure and re-bless
  freely on arrangement churn; never treat a current render as contract (the
  plan-as-API failure-mode's aid-surface cousin).
- **one-catalog-no-legacy** (`27V:rul-kill-legacy-diagnostic`) — the structured
  `DiagCode` catalog is the ONLY diagnostics mechanism; the legacy string-slug
  `Diagnostic` is being removed. Never add new emissions to it.
- **replay-editability-is-provenance** (`282:rul-replay-editability-is-provenance`)
  — every errorloom replay is a command in the closed structured grammar plus exact result bytes.
  The grammar admits simple argv, the ruled redirect set, native `cat`, and exact `echo $?`; it
  refuses quoting, pipelines, compounds, appends, arbitrary fd algebra, unsafe paths, and ambiguous
  redirects before dispatch. Prose is
  editable ONLY when the embedding consumer's driver returns typed `EditableRender`
  provenance for that exact invocation and result. Command names, flags, output
  formats, JSON/prose shape, prefixes, skeleton similarity, and `{{...}}` bytes grant
  no edit authority. Driving an invocation and exposing editable prose are separate
  capabilities.
- **replay-executor-ownership** (`282:rul-generic-executor-consumer-dispatch`) —
  generic errorloom owns the consumer-neutral driver/result API and reusable
  closed command runner; it knows no Dorc names, formats, or template
  policy. The embedding consumer owns exact-shape in-process dispatch and explicitly
  chooses whether a decline reaches generic execution. Generic fallback returns
  testable bytes only unless an explicit transformation-aware driver preserves
  provenance. Unsupported shell syntax is a grammar refusal, not a route to a host shell.
- **dorc-replay-is-production-semantics** — `dorc-loom` runs replayed `dorc` argv through
  `dorc_cli::parse_args_from`, builds the same immutable snapshot and engine options, injects only
  typed observation/clock/edge values, calls `engine::run`, and routes its ordered output events.
  A defining case spells its world with ordinary book/oracle/results sections and redirects; there
  is no canonical-payload fallback. Nonportable I/O and transport failures use closed typed
  `dorc-loom::edge_fault::EdgeFault` operation outcomes; the adapter injects those outcomes into
  production mappings and contains no diagnostic payloads. Internal invariant failures are narrower
  still: exactly the three scenarios fenced in `dorc-loom::defect`, reachable only as
  `$ dorc-loom --this defect`; production code cannot name either loom-only authority.
- **defining-case-catalog** (post-`282`-flip; loom-final as-built — `28L`/`28N`) —
  every code has exactly ONE defining case; the **committed transcript CASE is the
  authoring surface** and the generated locks are DERIVED from it
  (`282:rul-transcript-is-the-authoring-surface`). Cases live at
  `crates/aid/tests/<slug>.loom`; the locks at `crates/aid/src/{catalog,arrangement}_lock.rs`.
  The split: errorloom transports renderer-stamped editable sections and opaque variable
  identities; dorc-loom alone parses strict whole-token `{{name}}` (attached/backticked
  spellings legal since loom-final), resolves against the current typed payload, and
  compiles the fields. `dorc-loom publish CASE...` publishes both locks + affected cases;
  all candidate bytes and both fixpoints precede publication. It prints the register diff in
  {{hole}} spelling FIRST, and a publication that gives up a hole writes nothing, says which
  holes and why, stages what it computed, and exits nonzero until `--verbatim` confirms it
  (`30C:rul-any-hole-loss-confirms`).
  THE EDIT FLOW: `$EDITOR` the loom → `dorc-loom publish <case>`; `dorc-loom vars`/`sections`
  discover; `dorc-loom add-register <case> help` seeds a help register (a typed
  `HelpRegister` tri-state, never silent absorption); `--accept-metadata` acknowledges a
  deliberate `when-fires`/`why` change (silent metadata drift refuses). `message: None`
  renders `[unwritten: <slug>]` wearing its register's FACE (overtype IS the words-mint
  path — the empty loop finally closed); a pure-hole register's section wears its
  component's face (`aid/AGENTS.md` substitution-face-for-pure-holes). Sibling codes come
  from world-state/license variants ONLY, never grammar-fit; N same-world reason-sentences
  are COMPONENTS via a typed reason enum beside the payload, never sibling codes
  (`28L:rul-reason-enums-not-sibling-codes`). Foreign text is TYPE-sealed
  (`aid::foreign`; `is_foreign_param` is dead; `{{detail}}` means passthrough, only).
  THE LAW UNDER ALL OF IT (`28L:rul-editability-is-stamped-never-re-derived`): a render
  seat emits a byte-exact, total-cover, stamped part stream; no component re-derives
  structure/editability/word-boundaries from byte shapes; the committed transcript IS the
  seat's bytes at the canonical width — gate-held by
  `transcript_bytes_equal_production_bytes` + both lock byte-identity gates. Render seats
  take a `RenderCtx` (catalog + arrangement lookup + frame; width is a parameter, the
  canonical const binds only transcripts). The arc-close accounting of every prose
  surface, incl. the law-cited never-loom set: `notes/28N`.
- **a-section-edge-is-not-an-anchor** — a variable's anchors are the bytes immediately beside
  it; the section's own EDGE is not one. Insertion outside the first or last fragment is
  ordinary interior insertion, not abutment. Enforced by `Slot::edge` in
  `errorloom::editable`, never by a marker in the rendered bytes (loom text stays natural —
  no tags, no dividers, ever). Anchors match by CONTENT, not identity: an equivalent byte
  beside the variable satisfies it, which is why deleting a neighbouring clause does not
  cascade into the variable next to it.
- **flat-test-tree-and-loom-placement** (`288` §3, `rul-flat-test-tree` +
  `rul-slug-decides-loom-placement`; shapes re-cut at `30X`) — every case is a peer in a flat
  `crates/<c>/tests/` dir, classified by SHAPE, never by a marker file: `X.loom` (a case — the
  ONLY corpus shape; whole-product cases included, as shell sessions carrying `mocks/` and
  `expected.ran` as sections) · `X/book.sh` alone (a real-tools fixture, driven only under
  `DORC_E2E_REAL_TOOLS`) · anything else is an `.rs` battery's own fixture space. The dir
  round-trip case with its `NAME=value` marker grammar, the `X/cmd` lint case, and the
  multi-file `X/X.loom` shape are GONE (`[TYPED 2026-09-02: "no legacy e2e"]`). Placement is
  MECHANICAL: a canonical loom for a REGISTERED aid-slug lives in the ONE primary collection,
  `crates/aid/tests/`, so `crates/aid/AGENTS.md` is the registry that auto-loads on every loom
  edit (`288:rul-claudemd-fires-per-directory`); a tertiary loom pinning UNREGISTERED
  behaviour stays in its causative crate's `tests/`. ONE central runner
  (`crates/cli/tests/e2e.rs`, `harness = false`, targets declared explicitly under
  `autotests = false`) walks every `crates/*/tests/` and mints one named, filterable trial per
  case — so case DATA and `.rs` tests coexist in one flat dir; which driver proves a session is
  DERIVED and reported (`crates/cli/AGENTS.md`). The runner carries a DISCOVERY FLOOR over both
  populations: walking the wrong roots finds zero cases, and a suite of zero trials would
  otherwise exit GREEN. Never pin a case COUNT (`count-drifts`); non-empty is the floor.
- **error-authorship-tier** (human-typed 2026-07-18) — builders mint codes and
  defining-case structure with EXPLICITLY-EMPTY prose blocks (rendering greppably as
  unwritten); prose is a conductor/human act issued from the builder's when/why/how
  report. Never ship builder-authored error prose.
- **receipt-durable-write-only-report-back** (née whylog-write-only-replay) — the
  durable is the receipt family (`plans/30R`): an immutable graph of
  PlanReceipt / ApplyIntent / ApplyOutcome documents in one exact-byte validated
  envelope, published write-only through the local keyset/store edge
  (`dorc-receipt-local`). Read-back is REPORT-ONLY, through the sealed
  `dorc-receipt::report` boundary: recorded values never convert to live claims,
  licenses, plan authority, or cache input (`inv-recorded-values-stay-recorded`);
  recorded and re-derived conclusions stay distinct, disagreement included. Never a
  cache (rec-5); contents are host-metadata-sensitive without secret-recognition
  promises; widening contents clears `rul-durable-contents-reviewed-before-design`
  first.
- **decline-class-emission** (`27W`) — an oracle classes a deliberate decline by a
  plain-sh emission ON the declining path: `printf '<verb> <class> <tail>\n'
  >>"${DREP_V1:-/dev/null}"` (sink name STRAWMAN; the `:-/dev/null` default makes the
  idiom total off-Dorc). Verb + class vocabularies are engine-owned, append-only
  (v1: verb `decline`; classes {unsound, unmodeled, interactive, hazard} — starter set
  pending typed ack); unknown verb/class degrades to a generic note, never an error.
  Static-first: per-arm inventory always; per-site class when argv threads; the
  runtime emission is the only-opportunity fallback, deduped (site, arm, class).
  Runtime capture is LIVE, on a channel the controller exclusively owns: an artifact with any
  emitting check opens ONE per-attempt scratch directory with `mkdir -m 700` (rooted at a
  controller literal — never a host environment expansion), binds `DREP_V1` to a per-site file
  inside it, drains that file into `report` records, and unlinks per-file before an empty-only
  `rmdir`. A failed create EMPTIES the guard variable and the lane degrades to `/dev/null`,
  never retrying, never removing what is already there, and never failing a plan or an apply.
  The static tiers (per-arm inventory, per-site classing) are unaffected either way, and the
  authored idiom never changes because the sink VALUE is engine-supplied. Never restore a
  pathname-based capture protocol: the probe may not create, truncate, read, or unlink a host
  pathname it merely named (`rul-probe-writes-only-what-it-owns`).
  **The lane is LOAD-BEARING by design** (human, re-stated 2026-08-23): a record is a
  closed-set structured HEAD (verb, class, …) + the end-sentinel + an author-freeform TAIL
  last. The head is bounded, closed-grammar, and MAY feed decisions (always `Influenced`);
  the tail annotates the decision and is aid-only — placed last so overrun cannot reach a
  decision and freeform cannot be mistaken for structure. The rc-partition stays a flat
  sink; silent declines stay legal; classing is enhancement. The at-most completion
  witness is the `disturbs nothing-else` record on this lane
  (`ANALYZER-NEEDS:an-atmost-completion-signal`, ruled at `plans/30U` §5: mandatory
  tail for dynamic `disturbs` bodies; the finished-definition act in
  `disturbance_reaches`; absent by design for collide-only emissions).
  Noise-tolerant (`27W:rul-report-noise-tolerant`): ingestion never silently drops
  author emissions — unrecognized/free-form lines are retained (sanitized, capped,
  attributed) and print in full at max verbosity; default surfaces stay selected.
- **report-lane-versioned-entry** (`27W:rul-versioned-entry`) — the report sink's env
  NAME carries its format version; a new format mints a new name; recognized sink
  names are permanent once published (the `__role`-name posture).
- **report-surface-massaging-carve** (`27W:rul-report-surface-massaging`) — report/why
  surfaces may re-emit massaged code excerpts (contributing-lines slice, whole-comment
  attachment, marked elisions): authorship-implying, repair-directing, never
  byte-obligated. Binds ONLY the report/why render plane — the artifact byte-floor
  (two-surfaces) and the executable-plane never-synthesized-sh law are untouched;
  display-sh must never masquerade as runnable.
- **error-prose-conductor-flow** (`27U` §4/§5; `282`-flip retired the roster,
  `28A` §2p) — prose provenance is FOUR typed states, shared by the catalog and the
  arrangement registry under one absence idiom (`aid/AGENTS.md`
  prose-provenance-states): `None` → `[unwritten: <slug>]` · `ProseTier::Migrated`
  (pre-pipeline builder text, frozen verbatim, never re-minted) ·
  `ProseTier::Slop` (loom-authored without `--human`; the DEFAULT mint, whoever is
  driving) · `ProseTier::WrittenByHumanOnly` (only under `dorc-loom publish
  --human`, which refuses in an agent-marked environment; `DORC_HUMAN_COMMIT=1` is
  the escape). Re-minting over a human register PROCEEDS with an informational
  notice in an agent environment (reworking prose is what re-marks it; nothing is
  owed) and REFUSES for a person, naming `--human` to keep the mark and `--slop` to
  drop it. The `CONDUCTOR_AUTHORED` roster is GONE; enforcement is
  `loom_minted_registers_are_case_owned` (+ its arrangement twin) keyed to
  `is_case_owned(slug)`, the two fixpoint gates, and a commit-msg hook that refuses
  an AI-labelled commit growing the human census. Builders author ZERO user-facing
  strings, ever; prose is a conductor/human act (`27V:rul-error-authorship-tier`;
  human-typed 2026-09-04: a conductor MAY mint `Slop`-tier words on its own remit when the
  row is SHORT — a few English words around nested values, ids, numbers — or when words are
  needed to debug a complex nested display; the union is "just write it". An unwritten row
  drops its values, on purpose: pressure toward getting it written),
  authored at the transcript surface (looking at the rendered case) or, still
  sanctioned, by direct catalog edit from the structured metadata — promote-v2
  carries it behind the fixpoint gate, orchestrator-only. Prose burn-down is
  LAZY-by-design (`282:lean-machinery-now-prose-lazy`); `[unwritten:]` is a legal
  resting state (the prose-quality sprint is human-owned), and
  `mise run prose:census` is its instrument.
- **rul-chain-is-pull-only** (`27U` d4a) — the full numbered why-chain renders only
  on pull surfaces (`dorc why N` live / `--last`); plan stderr keeps compact
  attribution lines. Push stays ruthlessly selected even under the spike's
  kWARN tune-high.

## Build / test / run

The Rust toolchain is the root `rust-toolchain.toml`'s. **Use the mise
tasks — never hand-derive an invocation.** They carry the cwd, the env, and the
ordering that are easy to get subtly wrong, and they run from anywhere in the tree
(`dir` resolves against the root `mise.toml`, not your cwd):

```
mise run preflight <p>    # bounds-check disk + RAM before spending them (gate|bless|kani|lean)
mise run doctor           # READ-ONLY inventory: worktrees, target dirs, lane caches
mise run doctor:unused    # READ-ONLY hygiene report: what is sitting around unused (sizeless)
mise run build            # cargo build --workspace
mise run test             # unit + the case corpus
mise run test:e2e         # the case corpus alone: every loom as a shell session (both drivers
                          #   where both can run; `gate-two-drivers-agree`) + the Rust batteries
mise run clippy           # workspace clippy, -D warnings
mise run check            # every lint step over the whole tree, check-only (not a gate)
mise run gate             # the completion gate: the lint and test steps your changes route in
mise run both gate:full-quiet # builder completion: path-routed, both platform legs
mise run gate:arc         # conductor close: completion + applicable advanced verifiers
mise run gate:step -- X   # re-run one failed hk step, without reclassifying the change
mise run bless            # ORCHESTRATOR-ONLY golden re-bless (see below)
mise run bless:dry        # ... acceptance summary, zero golden writes
mise run bless:floor      # ORCHESTRATOR-ONLY: the one path that may write an `expected.emitted`
                          #   (*nix/WSL only — it needs BOTH floor binaries)
mise run bless:case -- X  # the SCOPED re-bless of one case (`bless` verifies the whole suite first
                          #   and cannot write while the case it would fix is the red one)
mise run loom -- ARGS     # the loom CLI on this workspace's toolchain (a bare `cargo run -p
                          #   dorc-loom` resolves the wrong rustc)
mise run coverage         # INSTRUMENT: analyzer-coverage rollup (never a gate)
mise run lint:docids      # docID dangling-reference lint (rides check)
mise run slugs            # regenerate root SLUGS.md, the generated slug index (the hook runs `slugs --check`)
mise run verify:check     # the binder's CHEAP check (the gates route it in; no external toolchain)
mise run verify:promote   # regenerate catalogue_lock.rs from corpus + claims (review = the diff)
mise run verify:translate-check # strict read-only comparison against committed Lean output
mise run verify:lean-badges # recompute Lean-owned badge evidence (Windows routes through WSL)
mise run verify:kani      # OPT-IN, Linux/WSL: the bounded-verification lane (one harness at a
                          #   time, memory-gated, CBMC reaped; trailing arg = one harness)
mise run verify:kani-check # compile the detached harness without invoking Kani
mise run verify:kani-setup  # one-time, Linux/WSL: fetch Kani's engine bundle into ~/.kani
mise run alloy -- FILES   # Alloy 6 headless over .als files or a directory: one adapter JVM per
                          #   invocation, each file parsed once, every command under CPU/wall/heap
                          #   caps, the child respawned only at a cap; JSON rows, `expect` judged;
                          #   preflight + the heavy-work lock ride it (`notes/30Y` § 3)
mise run assay -- SPEC.assay.md # compile a specification's fences into Alloy modules under
                          #   target/alloy/<stem>/; `--parse` checks them, `--check`/`--write`
                          #   run them against <stem>.lock.json beside the spec, incrementally by
                          #   key; `--only`/`--module` for one slice; `--hot|--gate|--official`
                          #   tiers; a solving pass writes its JSON report under .tmp/assay/ and
                          #   prints a summary ending in its path (`--json <path|->` overrides);
                          #   `--write` wants committed text; progress on stderr, so agents and
                          #   hooks run `assay-quiet`; exit 4 = unmeasured rows, 75 = contention
                          #   (`notes/30Y` § 2)
mise run assay-quiet -- SPEC.assay.md # the same, agent spelling: no progress lines
mise run check-quiet      # the lint gates, agent spelling: 0 bytes on success, loud on failure
mise run test:e2e-quiet   # the case corpus, agent spelling: terse per-case on success,
                          #   failures unabridged; same selection the bare task takes
```

`mise tasks` lists them with the full caveat text; trailing args after `--` append
to the task's last command. Reach for raw `mise exec -- cargo …` only for something
no task covers, and consider adding the task instead.

- The ONE runner (`crates/cli/tests/e2e.rs`, `harness = false`) mints ONE named trial per
  case, so `mise run test -- <substring>` filters by case name; a failure names the case,
  its proving driver, and the run seed (`DORC_SEED=<n>` replays the run; `$ export
  DORC_SEED=<n>` in the session pins the case).
- **task-bodies-are-shell-free** — mise pipes an inline task `run` through `sh -c` on
  *nix but `cmd /c` on Windows, and this project is developed on both. A task body
  therefore carries NO shell syntax: `dir` instead of `cd`, `[tasks.x.env]` instead of
  a `VAR=x` prefix, a `run` ARRAY instead of `&&`, a nested `mise run` to compose across
  differing `dir`s. There is NO `sh <script>` exception — git ships `sh` on Windows but
  does not put it on PATH, so such a task dies from PowerShell/cmd. Work that wanted a
  script goes in `crates/internal-tooling` (repo plumbing, NOT product code; the
  cargo-xtask pattern — it has NO dependents: the suite's shared seats live in the
  dependency-free `crates/testbed` below `cli`) as
  `cargo run -q --profile tooling -p internal-tooling -- <task>`.
- **tooling-runs-under-its-own-profile** — every invocation of the tooling binary carries
  `--profile tooling`, and a new task or hook step carries it too. Cargo unifies a shared
  dependency's features over the crates in a build, so a `-p internal-tooling` build and a
  `--workspace` build can resolve different feature sets and each re-copy its own artifact to
  the same `target/debug/internal-tooling.exe`; Windows cannot replace a running exe, so a
  workspace build died whenever a long tooling process (a bless, an official assay pass) was
  alive (`300:finding-bless-driver-self-lock-on-windows`). Under its own profile the tooling
  exe lives in `target/tooling/`, which no workspace build writes; measured 2026-09-29, a
  `cargo build --workspace` leaves it untouched. Tests keep the dev profile. The crate's
  dependency bar is therefore disk and cold-build cost, not feature unification.
- **one-shell-answer** — `dorc_transport::Posix::find()` is the ONLY place that answers
  "where is a POSIX shell": git's own userland on Windows (derived from `git --exec-path`,
  never hardcoded, never PATH-searched), plain PATH lookup elsewhere. The runner's sessions
  and gates, `plan`'s test-side `dash -n` net, the xtask binary, and the shipped `dorc-sh`
  (its shell is an edge VALUE resolved in `main`; no shell ⇒ `dorc-sh-no-shell`, exit 127)
  all consume it; a second copy is how the previous one silently rotted. It is PRODUCT code,
  homed in the transport crate because a shipped binary consumes it — never in the test
  substrate. Never resolve an interpreter by PATH order on Windows — `bash` there is
  `%SystemRoot%\System32\bash.exe`, the WSL launcher, which runs Linux binaries against
  Linux paths without a word.
- **windows-green-was-always-git-bash** (found 2026-07-26) — before this date every
  "Windows green" in this project was measured from git-bash, which supplies `sh`/`dash` on
  PATH. From a native shell the e2e runner `exit(2)`s, which takes `cargo nextest list`
  with it, so `gate:full-quiet` and `gate:full` both died before running anything. A shell
  is a HARD dependency of this corpus — Dorc's product is sh and these gates execute what
  they render — so the fix is to resolve one explicitly, never to drop the requirement.
- `DORC_E2E_QUIET=1` selects the terse per-case format (failures still print in full).
- **four-rung-gate-ladder** (r30) — a GATE is what you must pass before you may do
  something (commit, call work complete, close an arc), and it checks what YOU changed. One
  path-routed hk graph serves four fixed lifecycle rungs: blazing pre-commit · ordinary-resource builder completion
  (`mise run both gate:full-quiet`) · resource-heavy conductor close (`gate:arc`) ·
  direct per-tool investigation. The contributor chooses the rung, never a
  change-to-command decision tree; hk conservatively chooses applicable checks and
  `gate:step` re-runs one named failure. False-positive inclusion costs wall-clock;
  false-negative exclusion invalidates the gate. The heavy rungs and `alloy` run under the
  machine-global heavy-work lock (`internal-tooling exclusive`; one heavy task per machine,
  re-entrant for nested tasks): **exit 75 is CONTENTION, not a failure** — nothing was checked
  and nothing is broken; do other work and retry later, never poll, never delete the lock file.
- **verify-lane-family** (r30) — `verify:check` is routed into builder completion on both legs
  (cheap tier: catalogue coherence, unit/slug contracts, hole census, report currency;
  no external engine). `verify:translate-check`, `verify:lean-badges`, and
  `verify:kani` are path-routed arc-tier checks; their direct tasks remain independently
  usable and Windows self-routes WSL-only engines. Kani drives ONE harness at a
  time, memory-gated, CBMC reaped between each — never a bare `cargo kani` battery
  (`background-wsl-children-outlive-taskstop`) — and opens with a toolchain-less
  `cargo check` of the DETACHED harness crate, the only compile standing between a
  `core`/`analysis` signature change and a silently-rotted battery. `minispec/` is
  SPEC SURFACE under its own AGENTS.md's access laws — content is touched ONLY by a
  frontier-class model AND only with explicit human authorization
  (`law-spec-touch-frontier-human-only`, a two-part lock; conductors are not
  exempt, and builders never edit content there at all); the catalogue lock's
  promote is a spec-side act whose review is the git diff. The staged Lean build
  root is a MIRROR (sources cleared before copy; `.lake` and `lake-manifest.json`
  survive — deleting the manifest sends lake back to the network) and is keyed
  PER WORKTREE: a shared, accreting root is how a root module naming a deleted
  unit survived a green `lake build` (the r30 review pair; `30B`). The binder's own
  registry is `spike/verify/AGENTS.md`; `dorc-verify promote` exists and is the only
  sanctioned lock-writer.
- **kani-coverage-has-measured-walls** (r30) — harnesses declare EXACT concrete
  sizes (a symbolic length under reallocation is unaffordable, and the shape also
  arises INSIDE `union`/`intersection`, which insert element-by-element), so
  coverage is per-declared-size and deliberately lopsided; absorption, the
  ⊔/⊓-bounds clauses, and associativity over collection-shaped combinators are
  UNJUDGED at this tier at ANY size (each composes merges) — their seat tests are
  what they have. Never "fix" an unjudged law by widening a bound. Before authoring
  or modifying ANY harness, the `verified-core-discipline` skill's
  `references/kani-authorship.md` is the mandatory read.
- **fmt-is-a-task-in-every-session** — `mise run fmt` formats, agent session included:
  the task re-enables hk's fix mode for itself, because the session-wide `HK_FIX=0`
  that keeps the pre-commit hook check-only otherwise turns every fixer into its
  CHECK command — a run that prints the diff and rewrites nothing. That override is
  load-bearing; do not tidy it away, and never hand-derive a `cargo fmt` invocation.
  The detached kani/aeneas units are covered too (`cargo_fmt_detached`, glob-scoped to
  their dirs under `spike/verify/` — the `verify` crate itself is an ordinary member).
- **wsl-trust-per-worktree** — WSL keeps its own mise trust store; a fresh worktree
  needs a WSL-side `mise trust` before its first `mise run both` — and a SECOND
  one for the nested `spike/verify/aeneas/mise.toml`, or `verify:translate` dies
  on the untrusted nested config.
- **wsl-cd-not-bash-lc-cd** (found live by the spine executor, 2026-08-17) —
  `wsl -- bash -lc 'cd X && …'` silently runs in the PRIMARY checkout when the `cd`
  fails or resolves somewhere else, so the command greens against the wrong tree: a
  false green for any hand-rolled WSL invocation. Spell it `wsl --cd <path>`, and
  assert the branch or the toplevel explicitly before trusting what comes back. The bare
  `wsl --cd <path> -- mise run <task>` WORKS (WSL dispatches through the login shell, so
  `mise` has its PATH; verified three ways r30) — `bash -lc` is unnecessary and `sh -lc`
  dies on the zsh profile.
- **background-wsl-children-outlive-taskstop** (post-mortem 2026-08-15) — stopping a
  backgrounded harness task does NOT kill its WSL-side children: an orphaned CBMC
  once climbed to ~15GB and OOM'd the whole WSL VM (which killed the harness and the
  human's terminals). Reap explicitly with exact-name `pkill -9 -x <name>` — never
  `-f`, which once matched the killer's own wrapper shell. The name that survives is
  `cbmc`: it is a GRANDCHILD of `cargo kani`, so killing the driver leaves it running.
  (`verify:kani` already reaps it between harnesses — this bullet is for anything
  driving a solver outside that lane.) Heavy WSL solver/build work runs with
  per-item timeouts + reaping, and SERIALIZED across concurrent lanes
  (this workstation's 20GiB WSL cap is the binding constraint, not host RAM).
- **never-filter-a-task** — if a task is too loud, run its `-quiet` variant; if it has
  none, ADD one. Do NOT filter at the call site: `head`/`tail`/`grep`, and their
  PowerShell spellings `Select-Object -First/-Last` and `Select-String`, truncate the
  failure you needed AND hide the real exit code behind the filter's own (a `cmd | tail`
  reports tail's 0 however cmd died — that produced a false green in this repo on
  2026-07-26). On Windows also skip `2>&1` on a native command: PowerShell wraps each
  stderr line in a NativeCommandError and can flip `$?` on a process that exited 0.
  When output is genuinely too large to read, REDIRECT and filter the FILE
  (`mise run X > log 2>&1; echo "rc=$?"`): a redirect preserves the exit code and
  truncates nothing, a pipe does neither.
  **The tripwire is the `mise`/`hk` prefix at COMPOSE time, not the moment you read
  output** — reading this rule does not stop the reflex. Measured, twice, r30: agents
  filter `git log`/`ls`/`grep` legitimately for dozens of calls, then carry the pipe
  across into a task invocation by copying the shape of their own previous line. One
  builder did it again immediately after acknowledging the rule and restating the
  discriminator in its own words. What held was mechanical: never compose a command
  containing both a task-runner prefix and a pipe. Treat this bullet as a
  banned-token rule, not a judgment call — and note the aggravating shape, since
  both incidents took it: the `-quiet` variants exist precisely so filtering is never
  needed, so a filtered `*-quiet` task is always the wrong reach.
- Pre-commit gate set — every `hk.pkl` `linters` step but clippy (`cargo fmt --check` ·
  `cargo deny check licenses bans sources` · `typos` · the docID and slug indexes · the assay
  key-diff) plus the staged-path loom/e2e/minispec corpora. Whole-workspace Clippy is a
  path-routed builder-completion check: its invalidation-sensitive rebuild cannot meet
  the 2–3s hook ceiling (measured hook: ~0.74s without it; ~9.1s on the caught rebuild).
  Agent shells carry
  `HK_FIX=0` + `HK_STASH=none` (settings env), so the hook RUNS on your commits, check-only:
  refusals are loud, and it never rewrites files or stashes the tree under a running
  harness (fix-mode and stashing stay on for humans). Verified falsifiably 2026-08-13:
  fix-off refuses without rewriting; stash-none skips the stash cycle; default mode
  rewrites. Still run `mise run check` yourself before every commit (`mise run gate` for
  the lint and test steps your changes route in) — the hook is the backstop, not the habit.
  Never `--no-verify`.
- **known-broken-ack** — must commit a tree that will not compile:
  `DORC_KNOWN_BROKEN="<why>" git commit …`; the lint floor still refuses.
- **agent-surfaces-forced-plain** (r30, measured twice) — the token-billed spam in
  agent transcripts is hk's append-only fallback minting a fresh line per progress
  state-change, on EVERY commit's hooks; it was never ANSI (zero ESC/CR bytes in
  every capture — these tool backends present no TTY). `-q`/`--quiet` is the fix
  (0 bytes on success; failure diagnostics byte-identical — verified against a
  planted drift and a bad commit-msg); `-n`/`--no-progress` is a measured no-op
  here. Both are CLI-flags only, so the agent lint spelling is `mise run
  check-quiet`, and the hook-side fix is a conditional `hook.hk-*.command`
  branching on `HK_FIX=0` — HUMAN-APPLIED (it lives in the shared `.git/config`;
  the exact commands are ledgered in `300` §2). The settings-env channel also
  carries four defensive TTY-progress-off knobs (`HK_TERMINAL_PROGRESS=0` ·
  `CARGO_TERM_PROGRESS_WHEN=never` · `CARGO_TERM_PROGRESS_TERM_INTEGRATION=false` ·
  `MISE_TASK_OUTPUT` — but NB: `timed` is NOT a piped-no-op; it is a per-LINE
  DWELL filter that discards any stdout line another supersedes inside a second,
  the last one before exit included (measured 2026-08-16), while stderr passes —
  which is why nextest survived it and libtest, the doctests, and every
  `println!` tool did not; it is now inert for this repo's tasks, see the next
  bullet, and `prefix` is the honest setting). The law: AI-driven invocations
  stay append-only plain; the human's own terminal keeps every repaint.
- **failure-visibility-is-a-task-flag** (r30, measured lever table in
  `mise.toml`'s header) — EVERY task in the root `mise.toml` carries
  `raw = true`, and a new task joins them. `MISE_TASK_OUTPUT` configures mise
  ITSELF, so an exported value beats both `[tasks.*.env]` and the root `[env]`;
  `[settings] raw` is not carried by a project config; `--raw`/`--output` bind
  only the level typed — a nested `mise run` is RE-CAPTURED by its parent.
  Uniform rather than curated, because a curated set requires knowing which
  stream somebody else's tool writes diagnostics to, and guessing wrong loses
  failures in silence. Agent-facing terseness comes from the `-quiet` task
  variants, never from output filtering.
- **hk-drives-the-hooks** — `hk.pkl` is the one home for every hook step; `mise run
  check`/`fmt` are thin wrappers over `hk check`/`hk fix --all`, so no step is spelled
  twice. `mise run hk-install` is human-gated (it writes the shared `.git/config`).
- **commit-msg-gate-is-mechanical** — hk's `commit-msg` step REFUSES a message carrying an
  AI `Co-Authored-By` / `Claude-Session:` / generation footer, and refuses an agent-session
  commit whose label block omits `AI`. Authorship is spelled in the `.gitlabels` HEADLINER,
  never a trailer. `mise run test:hooks` self-tests it; a human committing from inside a
  session uses `DORC_HUMAN_COMMIT=1`.
- Before trusting e2e results, force a fresh `mise run build`; run the
  final e2e FOREGROUND with a generous timeout.
- **BLESS is EXCLUSIVE** — `BLESS=1 cargo test -p dorc-cli --test e2e` (wrapped as
  `mise run bless`) re-blesses ALL
  cases from whatever `target/debug/dorc` exists at that instant; concurrent agents
  share one `target/`. Never run BLESS while any build-agent is in flight;
  orchestrator-only, on a freshly-verified binary, resulting diff inspected
  case-by-case. Bless cannot prove an elision RIGHT — review by eye.
- **two-bless-paths-split-by-directory** — there are TWO blessing authorities (three, counting
  `bless:floor`, which is the e2e one under an explicit opt-in — `emitted-is-measure-once-ground-truth`)
  and they do not
  overlap. `dorc-loom publish CASE...` publishes the two generated locks
  (`crates/aid/src/{catalog,arrangement}_lock.rs`) plus the affected cases under
  `crates/aid/tests/` — in-process renders, no binary, no execution. `BLESS=1 … --test e2e`
  regenerates everything under `crates/cli/tests/` (whole-product loom transcripts and their
  `expected.ran` sections) by RUNNING the built binary. ORDER matters when both are due:
  publish first, then rebuild, then the e2e bless — a publish rewrites Rust prose the binary
  prints, so an e2e bless run before the rebuild goldens the pre-publish wording.
- **bless-honours-the-trial-filter** — the "ALL cases" above is the UNFILTERED run.
  Bless rides the runner's ordinary trial filter, so `BLESS=1 … --test e2e -- <substring>`
  re-blesses only the matching trials and leaves every other golden byte-identical
  (verified against a deliberately-drifted neighbour, 2026-07-26). Scoping a bless this way
  is how an unrelated drift stops riding in silently; the exclusivity rule above is about
  the shared `target/`, not about breadth. The floor mint (`bless:floor`) rides the same filter,
  and there scoping is load-bearing rather than merely tidy: unscoped, it would re-open every
  committed measurement in the corpus at once.
- **wsl-unix-leg-at-fold** (conductor practice made durable, 2026-07-26; first run
  caught a real Linux-only panic — `28F:finding-wsl-leg-first-blood`) — this box
  carries a full mise-in-WSL namespace, so the unix half of the previous bullet is
  SELF-SERVE: at any fold touching `cfg`-gated or path-handling code, run
  `mise run both <task>` and nothing else. The hand-spelled two-leg invocation this
  bullet used to carry is RETIRED, and so is the workaround it forced (the close batch
  ran its legs separately because `both` set no WSL-local `CARGO_TARGET_DIR`): the root
  `mise.toml` `[env]` now resolves the target dir per leg — cargo's own default on
  Windows and on a real *nix host, `$XDG_CACHE_HOME/dorc-wsl-target-<worktree>` inside
  WSL. Native-Linux and Windows builds therefore cannot clobber one shared `target/`,
  and concurrent lanes cannot clobber each other, without anyone spelling it. Riders:
  `clippy:clean`'s target dir COMPOSES onto that root rather than being a bare relative
  path (a relative one resolved to drvfs, where its `cargo clean` wiped the other leg's
  lint dir); anything reading build output goes through
  `internal_tooling::target_dir()`, never a re-derived `spike/target`; and
  perms-asserting tests exercise `/tmp` (real Linux fs), not drvfs `/mnt/c`.
- **preflight-bounds-before-spend** (r30, after two incidents: a WSL VM OOM'd twice
  under solver load and `C:` hit zero bytes free mid-gate) — every heavy lane now
  bounds-checks the machine BEFORE spending it: `gate:full*`, `bless`, `bless:dry`,
  `verify:kani`, `verify:lean` and `verify:translate` open with `mise run preflight
  <profile>`, which prints one line and exits nonzero when free disk (on the volume
  holding the profile's build cache) or available RAM is under the bound. The hot loop
  (`test`) is deliberately unburdened, and pre-commit MUST NOT gain it.
  Bounds live in one table in `internal-tooling`'s `preflight.rs`, each carrying its
  measurement's provenance in a comment — conservative round numbers, because a bound
  that fires spuriously is a bound people learn to skip. Two disk figures per profile
  (cold cache vs warm) selected by an O(1) existence check, never a directory walk.
  Each leg checks its OWN environment — the WSL VM's ~15 GiB cap is invisible to a
  Windows-side reading — so `mise run both preflight <p>` is the paired form. Under WSL the
  cache volume is a sparse `ext4.vhdx` that ADVERTISES its maximum (~1 TB) as free while it
  grows into the host volume and never shrinks on its own (measured r30: "789 GiB free" with
  `C:` at 2 GiB, twice to 0 bytes mid-build), so the WSL leg bounds on MIN(cache volume, the
  host volume holding the vhdx) and prints both; `doctor` on Windows lists the vhdx. The
  `kani` RAM bound is pinned ABOVE `verify/src/kani.rs`'s own per-harness
  `ADDRESS_SPACE_CAP_KB`, by a test, because a bound under the cap passes a machine the
  first harness cannot fit on. `DORC_PREFLIGHT=skip` is the escape hatch and says so in
  its own output: emergencies only. The workspace cache's warm/cold WITNESS is the
  PRODUCT binary `debug/dorc`, never `debug/` itself — the probe's own
  `cargo run -p internal-tooling` creates the directory before preflight executes,
  which made the cold branch unreachable; a witness the probe can create for itself is
  not a witness. And `mise run both <heavy>` is ORDER-DEPENDENT on this box: the WSL
  leg's build cache inflates `vmmemWSL` (`~/.wslconfig` sets `autoMemoryReclaim=gradual`: it
  drains in minutes, never instantly), and the Windows leg's RAM probe then reads that
  unreturned cache as pressure — run the Windows leg first (measured again r30: a WSL-first
  brief produced exactly this refusal), or wait a few minutes and retry once.
- **doctor-inventories-never-reaps** — `mise run doctor` is the read-only answer to
  "what is eating the disk": every registered worktree with size and clean/dirty/locked
  state, this leg's target dir broken down, and the `dorc-*` lane caches. It DELETES
  NOTHING — a reap needs a containment proof the tool has no business making. ~10s,
  because the sizes are real walks. Each leg sees only its own filesystem, so
  `mise run both doctor` is what puts the WSL lane caches beside the Windows worktrees.
  Nested worktrees are pruned from their container's total (the fleet lives INSIDE the
  primary checkout, so a naive walk doubles every lane).
- **unused-report-never-reaps** — `mise run doctor:unused` is the SOFT hygiene gate: every
  worktree (clean/dirty, tip landed in `ai/main` or not), every STRAY directory under
  `.claude/worktrees`/`.tmp/trees` that git no longer registers (`empty`, `landed`, or `UNIQUE`
  — compared by content against every branch and tag, `spike/target` and a `.git` pointer
  excepted), every local branch (merged, and
  whether anything has it checked out), and every `dorc-*` lane cache (whether the worktree its
  name is keyed to still exists — `live`/`ORPHAN`/`shared`, and `unkeyed` where no key can be
  derived, never guessed). Sub-second, and COMPARABLE by construction: sorted, no sizes, no
  timestamps, so the intended use is "same output at the start and the end of my work" and the
  difference IS the residue that work left. Sizes are deliberately absent — they move under
  ordinary work and would drown the signal; `mise run doctor` remains the separate disk
  question. Automatic reaping is NACKED permanently (it needs eyes in the loop, and a cache
  reaped without them defeats the point of a cache), so BOTH modes only ever report;
  `doctor_never_gains_the_power_to_delete` pins that against a future tidy-up. The cache
  families are re-derived here by rule from their owners (`mise.toml`'s `CARGO_TARGET_DIR`,
  `dorc_verify::lean_build_root`, `kani::build_root`) — move one, move this. Each leg sees its
  own filesystem, so `mise run both doctor:unused` is what puts the WSL caches (the only leg
  that has any) beside the Windows worktrees.
- **one-platform-green-is-not-cross-platform-green** (two live bugs, 2026-07-24) —
  `#[cfg(windows)]` / `#[cfg(unix)]` code is COMPILED ONLY on its own platform, so the
  gates never see the other side and it rots silently. Both landed bugs were invisible
  to a green Windows run: five `receipt_store` items reachable only from the
  Windows-only rename-backup path were `dead_code` on Linux (`-D warnings` ⇒ hard
  fail), and the `#[cfg(unix)]` shim `chmod` did not even TYPE-CHECK (`?` on an
  `io::Error` in a `Result<_, Diag>` seat). Gate a platform-only helper at every
  member rather than reaching for `allow(dead_code)`: gated, a cross-platform caller
  fails to resolve loudly; allowed, it compiles into a question the platform cannot
  answer. Anything touching a `cfg`-gated region must be checked on BOTH platforms
  before it is trusted: `mise run both <task>` runs it on both sides in series — whichever
  you started from, it adds the other — and fails if either leg does. No lint enforces it;
  the run is the mechanism.
- **platform-tests-live-in-named-regions** (`30Xc:dec-platform-tests-in-named-regions`) — a
  strictly platform-specific test goes in a module beside the other tests of the same code. A
  `for_<platform>` module makes that platform's condition and runs on every platform; an
  `on_<platform>` module is gated to that platform. A one-line doc on the module says what differs
  there. `grep -rn 'mod \(for\|on\)_'` lists them all. A test of general behaviour stays an
  ordinary test, even when one platform found the bug.
- **wsl-needs-a-modern-git** — the repo enables the `relativeWorktrees` extension
  (git ≥ 2.48); an older git (Ubuntu 24.04 ships 2.43) refuses the WHOLE repository
  with `fatal: unknown repository extension found`, so every git-touching step —
  `conduct-bless`'s golden listing, `dorc-loom publish`'s repository gate — dies.
  `conduct-bless` now pre-flights `mise` and `git` and REFUSES in a line rather than
  surfacing it after a ten-minute green build. Sharing one `target/` between a Windows
  and a WSL cargo is NOT implicated: units are host-hashed, and each platform's test
  binary bakes in its own `CARGO_BIN_EXE_*` path.
- Lint posture: the workspace lint table in `spike/Cargo.toml` is policy for new
  code — do not weaken it. Legacy crate-root `#![expect(..., reason)]`s
  self-ratchet; remove as layers are replaced; never add new ones to fresh code.
- **real-tools-lane-opt-in** (human-authorized 2026-07-18) — the ONE sanctioned
  real-external-invocation lane: `DORC_E2E_REAL_TOOLS=<comma-list>` (default
  UNSET ⇒ zero external invocations, zero real-tool PATH probes) runs the lint
  adapters against REAL, mise-pinned, read-only linters (shellcheck,
  checkbashisms) over repo-local fixtures only. A listed-but-absent tool FAILS
  the lane loudly (opt-in implies require-tools). Never default-on; never
  golden-pins upstream message text (structural + stable-code assertions only);
  never touches files outside the worktree. Real mutators remain forbidden
  everywhere. The lane reads the lint EXIT TRICHOTOMY, never `rc != 0`: 0 (clean) and 1
  (findings) both mean the tool RAN, and only the operational rc 3 — where `--require-tools`
  reports an absent tool — is absence (`289:rider-real-tools-lane-rc-bitrot`, fixed; the old
  reading false-failed on a correct error-severity finding). Windows caveat, by design and
  unchanged: `checkbashisms` is a perl script `Command::new` cannot spawn there, so list only
  `shellcheck` on Windows and run the checkbashisms half on *nix
  (`e2e/lint-real-tools-setup.sh` documents the discovery-vs-spawn mismatch).

- **floor-differential-lane-opt-in** (`28K` §10 bitem8; `mise run test:floor`) — the SECOND opt-in
  real-invocation lane, and the executable half of `two-binary-floor`. A case opts in by carrying an
  `expected.emitted` section: its book is a SENTINEL MANIFEST (a which-am-I emitter), and gate-9
  strips it, runs it under every binary named in `DORC_E2E_FLOOR_SHELLS` (default UNSET ⇒ the gate
  does not fire), and requires them to agree with each other AND with the committed bytes. NB (measured
  2026-08-22): `gate:full-quiet` ROUTES `test:floor` whenever floor-shaped paths are staged,
  so a floor case must agree on BOTH platform legs — the Windows half-floor included — and
  no manifest cell may observe a platform-bound value (the rail's `$0` spelling is one).
  Disagreement BETWEEN the binaries is itself the verdict: the construct is outside the base
  dialect. Resolution goes through `dorc_transport::Posix::floor` — `one-shell-answer`'s seat —
  which REFUSES rather than substituting, because a differential answered by the wrong shell is
  worse than one not run. Windows has no `posh` in git's userland, so there the lane measures a HALF
  floor (dash alone) and the WSL leg is where the real `posh ∩ dash` answer comes from.
  **`printf` IS NOT A BUILTIN IN `posh` 0.14.1** (measured 2026-07-31; it is one in dash): under the
  ordinary mocks-only PATH a posh body emits NOTHING, so this lane alone joins the floor binary's own
  userland to the mocks. The corpus's inert-mocks rail is therefore dash-shaped, and no oracle body's
  `printf` emissions have ever been exercised under posh.
  Measured alongside (2026-08-15): posh's `echo` DOES process backslash escapes and DOES honour
  `-n`, agreeing with dash on both — so no real dash∩posh divergence has yet been found to exercise
  gate-9's disagreement branch, and the test that pins it substitutes `dash,bash` (bash's `echo`
  processes neither). The dialect's `echo` ban is a quality ruling, not a floor disagreement.
- **emitted-is-measure-once-ground-truth** (r30, closing a gap that bit three lanes) — an
  `expected.emitted` section is what the floor BINARIES said, not what the engine renders, so the
  ordinary bless has no authority over it and now says so: `BLESS=1` REFUSES any case carrying the
  section, in one line naming the mint below, before materializing anything.
  The ONE write path is `mise run bless:floor -- <case>`: an explicit double opt-in (`BLESS_FLOOR=1`
  AND `DORC_E2E_FLOOR_SHELLS`, half-spelled ⇒ refuse before any case runs) under which the lane
  re-measures the manifest and commits it together with the transcript and the digest inside it, from
  one run, so nothing is hand-computed and the three cannot drift apart. Two refusals survive the
  opt-in: disagreement BETWEEN the binaries (that verdict is the floor's, never blessed away) and a
  mint answered by fewer than two of them — which is why the mint is a WSL/*nix act, git's Windows
  userland having no `posh` to ask. Minting rides the ordinary trial filter, so it re-opens the named
  case's measurement and no other; it is byte-stable over an already-correct case (verified over all
  eleven committed floor cases, 2026-08-15).

## Code style

- Newtypes over bare integers/strings; make illegal states unrepresentable.
- **lexical-fences-are-human-ack-instruments** (human-typed 2026-08-31; scope
  sharpened same day) — do NOT mint lexical/grep-shaped gates AS BACKSTOPS TO
  TYPECHECKING (allow-lists, two-way rosters, or source-text checks enforcing a
  property the type system should carry): an agent that edits the fenced code
  just edits the list beside it, so an agent-maintainable backstop is
  ~valueless and actively DISINCENTIVIZES proper typing discipline. The
  valuable ones are exactly those the human explicitly asked for, valuable
  BECAUSE their lists are human-ack-only surfaces. Scans over inherently
  TEXTUAL material (declared-source rosters, frontmatter, string literals) are
  ordinary instruments, not this rule's target — but instruments REPORT:
  deleting anything user-facing on an instrument's say-so stays a
  conductor-at-least, human-maybe decision (a quietly disappearing user-facing
  string has many ways to be a bad thing). Prefer type/structural enforcement;
  where only a lexical backstop would serve, flag up instead of minting.
  Existing fences stand — do not remove them in passing.
- Doc-comment every public type/fn with *why*, citing the research slug it
  implements. Avoid what/how comments on self-evident code (~10% comment budget,
  brutally brief).
- Rust convention is 4-space and `rustfmt` enforces it (project convention beats
  the human's global 3-space preference).
- Tests: brutal, adversarial integration tests + DST systems-tests over exhaustive
  unit coverage; each test carries a reasoned argument for the invariant it pins;
  repetition in tests is fine. Honor anti-masking-tests (above).
- **xfail-pins-ride-one-seat** (`30A` d3; r30) — target behavior the engine does not
  yet implement is pinned through `dorc_testbed::xfail::xfail_until` (a loom pins the same
  registry through its `xfail: <pin-slug>` key — `crates/cli/AGENTS.md`), registered
  in its `PINS` with a semantic trigger and a ROUND-MARKER horizon (never a date —
  unrepresentable by type); `CURRENT_ROUND` there is bumped by a conductor at
  round-open, and an expired horizon reddens `xfail_census` until the pin greens or
  is re-horizoned (the `Deferred.why` field is required — a slip cannot exist
  without its reason). A pin's setup lives OUTSIDE its closure; interim behavior is
  a separate test whose name says interim; `mise run xfail:census` renders what is
  owed and by when.

## Boundaries

- **Never edit** the worktree-root human docs: `README.md`, `DESIGN.md`,
  `IMPLEMENTATION.md`, `TODO.md`, `AGENTS.md`, root `CLAUDE.md` — surface problems
  upward instead. The LLM-maintained root docs (`USER_STORY.md`, `KNOBS.md`,
  `ANALYZER-NEEDS.md`, `AID-NEEDS.md`, `TODO-ADDTL.md`) are edit-and-commit for
  in-place human review (the human deletes what they disagree with); keep them
  living, task-focused, and free of session chronology ("updated by X during Y"
  never appears in them — conductor-tier edits only, not casual subagent edits).
- **Never read** `Research/quarantine-DO-NOT-READ/` (and the spike2 code under `Research/notes/quarantine-DO-NOT-READ/`)
  or `Research/corpora/` unless the orchestrator explicitly hands you a pointer.
- Spike design notes (what strained, where, confidence-marked) go in
  `Research/notes/` as numbered notes: append-only, new note per chunk, never edit
  a prior note; check the tree before minting an ID.
- Commits: small + granular + frequent. `(AI <labels>) terse one-line message` per
  `.gitlabels`; the `AI` label is mandatory; no `Co-Authored-By` trailer; never
  push. Run `mise run check` first.

## Spawning subagents (supervisor law — mandatory)

- Every subagent prompt begins with the **Safety block** (verbatim, above), then:
  - **step-zero** (worktree agents only — `isolation: worktree` bases agents on a
    possibly-stale `main`): verify `pwd` FIRST, then `git -C <that absolute path>
    switch -C <task-branch> <the lineage branch the conductor named>`, then verify
    the tip hash matches what the conductor stated. EVERY git command in the lane
    carries `-C <own worktree>`, never a bare `cd` (`worktree-file-access-law`).
    Name no branch here — the brief carries it. **step-0.5**: `mise trust`, and
    again inside WSL before the first `mise run both` (`wsl-trust-per-worktree`).
  - **step-one**: an EXPLICIT read of root `README.md` + `DESIGN.md`, this
    `spike/AGENTS.md`, and the crate's `AGENTS.md` — before any task material.
    Then exactly the note-slugs the orchestrator hands it. Pass absolute paths.
- Hand it the specific invariant slugs it must honor; require it to flag (never
  resolve) any `tc-*`-shaped judgment call; require it to report back context
  other subagents must maintain.
- Every builder brief MUST forbid sub-spawning in so many words: "do the work
  yourself; you MUST NOT spawn subagents." (Sonnet-class agents have an observed
  recursive-self-delegation failure mode; never hand sonnet-tier a brief without
  the clamp.)
- Propagate the naming discipline (`270` §1) into every brief: hyphenated
  full-word slugs; `docID:slug` for outside references; subscript old opaque
  labels once ("né P5").
- Briefs that churn tests/fixtures carry the comment budget rider (`24P` §8:
  rip-don't-update + a hard numeric budget + the counting command; structural
  banners in large data tables are noted separately, not billed).
- **worktree-file-access-law** (`27U` §2 — two incidents, one root cause) — a
  worktree agent's every Read/Grep/Edit/cite lives under its OWN worktree; the
  primary checkout is radioactive for ANY access, read-only included; re-verify
  `pwd` + branch before every MUTATING git command, not merely before commits.
  Spell mutating git as `git -C <own absolute worktree path> …`, never behind a
  `cd` prefix: a vanished worktree does not error — the shell silently relocates
  into a SIBLING tree, and a cd-relative `reset`/`switch`/`clean` then targets
  someone else's work (near-miss 2026-08-15: a reaped builder worktree dropped
  its shell into the conductor's tree with a `reset --hard` queued; only an
  `&&`-short-circuit stopped it). Harness-reaped worktrees are a live hazard for
  long lanes; a builder that finds its tree gone STOPS and reports, never
  re-creates or re-aims by hand without conductor direction.
- **map-then-execute-split** (`27U` §4) — big-bang dispatches split map-and-rule
  (proposal + conductor rulings + a mechanical spec) from execution (fresh
  budget, zero re-derivation); the checkpoint between them is where conductor
  review catches grounding errors and license bugs cheaply.
- **foreground-final-verification** (`27U` §2) — a builder's FINAL verification
  runs foreground; ending a turn awaiting your own backgrounded task strands
  the lane (the wake-up goes to the conductor, not you).

## Confidence + reference discipline

- Mark uncertain claims: `+SURE` / `~SUSPECT` / `-GUESS` / `--WONDER`.
- Slugs: hyphenated, full English words, HARD MINIMUM three words
  (`finding-guard-bytes-travel`, never `q-2`/`W3`); outside-document references
  carry the minting doc's ID (`docID:slug`).
- Reuse `KNOBS.md` and existing corpus slugs rather than re-deriving a tension or
  concept under a new name; unroll opaque legacy labels at point of use.
