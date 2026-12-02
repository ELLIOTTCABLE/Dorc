# 316a — Alloy checking speed: the solver, its build, shards, and CI: a ledger

> AI-authored (Fable 5.2, 2026-11-28 to 2026-11-30, the human present). Notes-tier ledger of the
> arc that ran beside the sittings of `notes/316`: how fast, and how trustworthily, assay checks
> `specs/311-identity.assay.md` and `specs/311w-identity.tests.assay.md`. **[TYPED]** is the
> human's own words, verbatim, in double quotes. **[HUMAN]** is the human's position in the
> conductor's wording. **[CONDUCTOR]** is the conductor's and is not acked unless a human line
> beside it says so. **[BUILDER]** is a builder's or scout's report, taken as reported and not
> re-run by the conductor. Every measurement is AI-run process evidence, and most are a single
> run. Grades: +SURE / ~SUSPECT / -GUESS / --WONDER. What assay is stays `notes/30Y`; the macOS
> lane's own record stays `notes/30Xc`. Successors append sections; they do not rewrite an
> earlier one.

## § 1-the-remit-and-the-posture

- **[TYPED]** "The goal here is correctness, not wallclock; but in this arena, performance
  *feeds* correctness, as it increases confidence in green results / increases the available
  timeout-budget for the adversarial solver."
- **[HUMAN]** doing nothing was a valid outcome of the arc, and the better one wherever a
  committed change carried any correctness risk.
- **[TYPED]** on what the specification tier is for: "this spec-suite isn't battle-bound, it
  primarily exists to *prevent LLMs from churning backwards*." And: "This is a *tool to derive
  design monotonicity*, not a spec bound for publication and re-implementation by 4 vendors with
  a collective two-million users."
- `lean-scope-six-is-probably-enough` **[TYPED]**, a lean and expressly not a ruling: "My lean is
  "no counterexample at 6" is probably fine-enough by our standards to move on to more productive
  things, for example - that's not a ruling, just an example of my head-space."
- **[TYPED]** 2026-11-30, when the wall-clock became the subject: "Again, correctness is
  inflexible: no path forward that actually weakes our safety here can be taken; I'm *exclusively*
  searching for safe options. There may be none."
- **[TYPED]** "At some point recently the bottleneck stopped being my design-attention and started
  being CI-work; that's bad."
- **[TYPED]** on the limit of any solver change: "the spec will continue to grow, and it's clear at
  this point that it's substantially pushing the bounds of what Alloy is appropriate for;
  *regardless* of solver, this has been a 3-4+ hour CI step every time the lock needs to be
  bumped, during active work."

## § 2-what-the-locks-held-before-any-change

Read first-hand from the committed locks of 2026-11-28, both written by CI under sat4j.

- `fnd-two-laws-had-no-answer` (+SURE) — of 311's 31 rows, 28 were definite and as expected, one
  was the accepted counterexample (`law_exclusion_readings_agree`), and two were timeouts at the
  1800 s ceiling, both in the solving phase at about 650,000 clauses:
  `law_compare_disjoint_is_sound` and `law_region_disjoint_is_sound`. A timeout is no answer; an
  edit that broke either law would have turned nothing red.
- `fnd-kills-below-their-laws-scope` (+SURE) — of 311w's 95 rows, two kills were timeouts and five
  kills that expect a bad world found none. Four of those five ran at scope 5 against laws asked
  at scope 6.
- `fnd-the-sparing-law-is-asked-at-four` (+SURE) — `law_sparing_is_sound` runs at scope 4, below
  `314:prx-four-atoms-is-not-five`.
- **[CONDUCTOR]** on `313` § 1.2 (a defining fact becomes a named premise), set aside:
  - It is sound for a `check`, which can only go redder when asked about more worlds. The hazard
    is a `run` (a premise twin, a kill, a hole witness) that reads a table through other
    definitions and omits the premise: it can be satisfied by a world whose table is garbage.
    Nothing mechanical finds such a run today.
  - For a command that does read the tables, a premise and a fact are the same formula. So it
    cannot be what made the two laws finish in `314` § 5; § 3.2 below shows glucose alone does
    that (+SURE).
  - It buys the roughly 20 s of translation, per command, for commands that read no table. That
    is the hot loop's gain and a small part of an official pass.
  - If it is ever done, the guard goes first, in the adapter, from Alloy's own resolved program.

## § 3-the-solver

### § 3.1-rulings

- **[TYPED]** "The cross-platform requirement is for the product; not for the back-rooms tooling
  that checks our logic against ourselves when doing design-work."
- `rul-the-locks-solver-has-no-fallback` **[TYPED]** — "There should not be solver 'fall back',
  for the reason you stated. Whatever solver we commit to the lock, must be required to validate
  against that lock, full stop."
- `rul-solver-choice-rests-on-correctness` **[TYPED]** — "The decision should rest only on
  correctness (and performance-where-it-yields-correctness), not platform-support." **[HUMAN]**
  a contributor rarely needs to run assay; if a platform ever becomes a barrier, the solver
  changes for the whole project. This replaces `30Yf:arch-three-platforms` as far as assay's
  solver goes.
- **[TYPED]** "you're green to apply the change." Assay and the runner solve with glucose;
  `notes/30Y` § 3 says so.
- **[CONDUCTOR]** returning to sat4j was weighed on 2026-11-30 and not taken: it would be even
  across platforms by being slow on all of them, and it gives the two laws of § 2 back to
  timeouts.

### § 3.2-what-was-measured

On the workstation under Windows, glucose, 600 s per command, over the generated modules of the
text the sat4j locks were written from.

- `fnd-glucose-agrees-on-every-definite-row` (+SURE) — the 29 definite rows of 311 returned the
  same results as the sat4j lock.
- `fnd-glucose-answers-the-two-laws` (+SURE) — `law_compare_disjoint_is_sound` returned no
  counterexample in 126 s and `law_region_disjoint_is_sound` in 163 s.
- The two timed-out kills of 311w stayed timeouts at 600 s.
- `fnd-the-sparing-law-holds-at-five` — on a copy with the scope raised to 5,
  `law_sparing_is_sound` returned no counterexample and its premise twin an instance, each in
  about five minutes. Not in the lock; the specification still asks at 4.
- `fnd-three-dead-kills-are-not-starved` — on a copy with the scope raised to 6,
  `kill_same_is_sound_identified_in`, `kill_same_is_sound_root`, and
  `kill_same_is_sound_closes_lends` still found no world; `kill_disjoint_is_sound_identified_in`
  timed out. **[CONDUCTOR]** so at scope 6 the walk's SAME law does not rest on those three
  statements, or the model does not connect them; which one is a reading of the design.
- **[CONDUCTOR]** a kill that finds a world at a smaller scope stays a valid witness when its
  law's scope grows, so raising a law's scope does not oblige moving its satisfied kills. An
  earlier statement of the conductor's to the contrary was wrong.

### § 3.3-the-first-glucose-lock

- CI's official pass under glucose took 3 h 02 min; the sat4j pass over the same text before it
  took 4 h 12 min and matched the then-committed locks.
- `fnd-the-first-glucose-lock-moved-two-rows` (+SURE) — against the sat4j locks: 311 had 29 rows
  equal and the two laws of § 2 now `no-counterexample`; 311w had all 95 results equal, its two
  timeouts included. No definite result changed and none was lost.
- `fnd-book-rows-count-two-fewer-clauses` — the 47 book rows of 311w each report two fewer
  clauses under glucose than under sat4j, variables and results equal; the law rows do not
  differ. ~SUSPECT the two solvers count clauses differently; not confirmed.
- **[HUMAN]** that lock was accepted and committed. The specification has moved since, so it
  describes earlier text.

## § 4-where-the-wall-clock-goes

### § 4.1-findings-from-the-ci-log

- `fnd-official-children-take-whole-modules` (+SURE) — the official tier hands each child a whole
  module. 30 of 311's 31 commands are in `laws`, so they ran one after another on one child: 77
  minutes. 311w's 16 modules shared three children: 105 minutes.
- Every command pays about 20 s of translation before it solves.
- `fnd-ci-solves-far-slower-than-the-workstation` (+SURE of the figures) — same text, same
  solver id: `law_compare_disjoint_is_sound` 126 s on the workstation and 899 s in CI;
  `law_region_disjoint_is_sound` 163 s and 1039 s. Translation took about 20 s in both places.
  § 5 is the cause.
- **[CONDUCTOR]** the cap that `316` § 7.4 records on the two persistence laws (384 s on the
  workstation, over 1800 CPU s in CI) is that same gap, so the defect of § 5 forced it and not
  the laws.

### § 4.2-three-things-called-a-split

**[CONDUCTOR]**, put to the human on 2026-11-30:

- *Split the work.* Each command is an independent question, so answering them in more processes
  or on more machines changes no answer. Tooling only.
- *Split the keys.* A row's key covers every definition of its document
  (`314:key-any-definition-moves-every-key`). A command's answer depends on every signature,
  every fact, and the definitions that the command or a fact calls; a definition nothing calls
  cannot matter. A key narrowed to that, computed from Alloy's resolved program and never from
  text, would let an added law, hole, kill, or book re-solve only its own rows. It would not
  help an edit to a fact, a signature, or a widely called truth predicate. The key is the lock's
  honesty, and the official tier, which ignores keys, is the belt.
- *Split the model.* `notes/313a` stands: every fact and signature bears on every command, so a
  part checked alone has not been checked. No safe form was found.

Rulings:

- **[TYPED]** "I ack obvious tooling-fix, as well as A, as easy "just do it."" The tooling fix is
  children that take less than a module; A is the first split.
- `lean-narrower-keys-stay-tabled` **[TYPED]** — "B sounds more invasive and is worth keeping as
  a tabled option, at first blush, I suspect?"
- **[CONDUCTOR]**, said and not ruled on: narrower keys take nothing off CI's official pass.
  What they could change is who waits: an additive edit could be locked from a local pass, with
  CI's full pass confirming afterwards, if a lock committed that way is accepted.

## § 5-the-linux-and-macos-solver-libraries-are-unoptimized

- `fnd-the-gap-is-the-operating-system-not-the-machine` (+SURE of the figure, one run) — the same
  law on the same workstation under WSL took 641 s, against 126 s under Windows.
- `fnd-the-jars-linux-glucose-is-built-without-optimization` **[BUILDER]** (+SURE by its account:
  it disassembled both libraries and hashed the ones each JVM had loaded) — the Alloy 6.2 jar
  holds one glucose library per platform. The Linux one is compiled with no optimization and
  with assertions on; the Windows one is optimized with assertions off. Alloy's build never asks
  for a release build, and the Windows cross-toolchain adds one by default where the Linux one
  does not.
  - The clauses handed to the solver hash the same on both platforms, and the binding passes no
    options.
  - On a satisfiable problem, optimized and unoptimized builds on both systems returned the
    same model bit for bit, so the gap is speed per step and not a different search.
  - An identical sat4j search ran slightly faster under WSL than under Windows, so WSL is not
    slow at this work in general.
  - Building glucose twice from Alloy's source with one compiler, optimized and not, gave a gap
    of 3.3 to 5.4 times.
  - The macOS libraries show the same signs (~SUSPECT; not disassembled or timed).
- The upstream report is [B-alloytools-issue-352-2026] (the conductor read it: opened
  2026-10-15, open, with an open pull request to build the natives optimized).
- `fnd-the-heavy-work-lock-is-per-platform` **[BUILDER]** — Windows and WSL each keep their own
  lock file, so one heavy task per machine is not enforced across the two.
- `fnd-the-solver-writes-on-the-reply-channel` **[BUILDER]** — glucose's native code prints
  status text on the stream the adapter uses for its replies. In 2 of 300 satisfiable solves a
  reply arrived glued behind that text and was dropped; the solve was then recorded as a timeout
  it was not, and a parse call would wait without end. The reader now recovers the reply
  (§ 6.3).

## § 6-the-solver-is-built-from-pinned-source

### § 6.1-rulings

- **[HUMAN]** macOS is a platform the human works on, and the fast solver is wanted there.
  **[TYPED]** "I use both Intel and ARM macOSes, unfortunately."
- **[TYPED]** "Ack the custom build of glucose." And: "Ack on loud-fail, ack on
  record-but-don't-key."
- `rul-the-solver-build-is-recorded-never-keyed` — **[TYPED]** "I do not necessarily feel that the
  lock-results need to match on a local dev's hot-loop machine. I need agents to be able to
  *experiment* against the Alloy; but the final run in CI is what the lock, well, locks against."
  **[CONDUCTOR]** `30Yf:key-platform-recorded-not-keyed` already covers it: the jar holds a
  different glucose library per platform under one key. So the key is untouched, each row
  records which build solved it, and a lock matches by key on every machine.
- `rul-loud-when-the-built-library-is-absent` **[HUMAN]** — a pass told to require the built
  library refuses before it solves; any other pass warns once and solves with the jar's copy.
  CI's assay tasks require it.
- How the library reaches a machine was settled in three steps:
  - a release on this repository was set aside. **[TYPED]** "That also avoids publishing a
    version of someone else's project, as a 'release' of *this* project, which is fairly
    nonsensical to me."
  - **[HUMAN]** an expiring CI artifact was preferred for a time, its expiry wanted as a
    forcing function against keeping the mechanism.
  - then, **[TYPED]** "building glucose becomes a part of the build; each
    platform/builder/contributor caches it themselves locally." **[CONDUCTOR]** taken: no fetch
    of a binary, no credentials, nothing that expires, every architecture covered, and each
    machine compiles pinned source itself.
- `rul-one-pinned-compiler-builds-the-solver` **[TYPED]** — "I mean a stable base for any
  contributor who clones the project. This *should be temporary*, so it shouldn't be
  overcomplicated; but it should also be singular/straightforward/one-path-forward." And:
  "(C++ should not become a dependency for Rust builds, though.)"
- **[HUMAN]** a builder may install C++ tooling through mise in its own worktree; a need for
  system-wide setup is brought to the human.

### § 6.2-as-built

**[BUILDER]** throughout; what is, is `notes/30Y` § 3.

- On Linux and macOS a solving pass fetches glucose's source and Alloy's JNI glue at exact
  commits, each file checked against a digest, compiles them in release mode with the zig
  release the root `mise.toml` pins for those two systems, and caches the library under the
  build directory, named by everything that determines it. Windows builds nothing and keeps the
  jar's library.
- zig puts one binary on the path. With and without the pin, every compiler and linker name a
  Rust build looks for resolves the same.
- Before a pass solves, a probe JVM launched as the adapter is checks that the built library is
  the only glucose mapped.
- A row's `solver_build` reads `local-release` with the two source revisions, or `jar-bundled`.
- No key moved: every key of both documents, and one solved row across three set-ups, came out
  the same before and after.
- It builds for a fixed baseline target and not the machine's own processor. A native build
  carried instructions and a C-library requirement that a cache restored on an older machine
  would not meet, and it solved no faster.
- Glucose's source includes zlib and never calls it; the build supplies a two-line stand-in
  header and links none.

### § 6.3-what-it-measured

**[BUILDER]**, `law_compare_disjoint_is_sound`, same verdict in every row.

| where | the jar's library | built from the pins |
| --- | --- | --- |
| the workstation, Windows | 126 s | (not built there) |
| the workstation, WSL | 641 s and 673 s | 136 s |
| CI, Linux, fresh runner | 899 s (inside a three-child pass) | 143 s |
| CI, macOS on Apple silicon, fresh runner | not measured | 212 s |

- The build takes 6 s under WSL, about 25 s on a Linux runner, and about a minute on a macOS
  runner. zig is about 55 MB to fetch and about 415 MB installed.
- Not verified at the time of writing: Intel macOS, Linux on ARM, other macOS releases, a machine
  behind a proxy. A cached library that is later damaged is not rebuilt until its directory is
  removed.

## § 7-shards

- The human's ack is § 4.2's. A builder was given these rulings by the conductor
  (**[CONDUCTOR]**, none acked one by one):
  - `rul-a-unit-is-a-command-bound-to-its-conjunction` — a child takes one command, except that a
    book's conjunction and the commands it covers stay together, since the official tier
    compares the two verdicts.
  - `rul-the-shard-plan-is-a-pure-function-of-committed-input` — every shard and the merge
    compute the same assignment from the compiled document, the committed lock, and the count.
  - `rul-a-shard-writes-a-partial-never-a-lock`, and `rul-the-merge-refuses-any-gap`: a missing,
    doubled, or mismatched shard is a refusal and never a `not-run`; merged rows enter the one
    judging and writing path an unsharded official pass uses.
  - per-command caps unchanged; one child per shard job, so a neighbour does not inflate a
    command's CPU-second budget; the shard count and the runner's label one parameter each.
- **[TYPED]** "we've changed the sharding algorithm a bit at my direction." The change was made
  between the human and the builder and is not known to this ledger.
- **[CONDUCTOR]** CI's shard tasks need the require setting of § 6.1, or a shard job would fall
  back to the jar's library in silence.

## § 8-ci-capacity-and-the-rest-of-ci

- `fnd-the-free-tier-allows-twenty-concurrent-jobs` (+SURE, read 2026-11-30) — for a public
  repository on the free plan: 20 concurrent jobs on standard runners (5 of them macOS), a
  matrix of up to 256 jobs a run, six hours a job [A-github-actions-limits-2026]; standard
  runners "free and unlimited on public repositories", four processors and 16 GB for Linux and
  for Windows, with free Intel macOS runners listed beside the Apple silicon ones
  [A-github-hosted-runners-reference-2026]. Larger runners are for organizations on paid plans
  only.
- **[HUMAN]** a paid runner would be considered only per use, never by the month. **[BUILDER]**
  (a scout's reading of each vendor's page, not re-read): several providers bill by the minute
  at fractions of a cent to a few cents for a four-processor runner. Not needed while the free
  tier holds.
- GitHub's own guidance is against self-hosted runners on a public repository
  [A-github-hosted-runners-reference-2026 and its security pages, read by the scout].
- In passing, since it is not this round's subject: the `rust` lane had gone red on Linux from
  newly published advisories and on Windows from a moved layout in Git for Windows, both outside
  the repository; both are repaired, the advisories by the security lane's dated exceptions. The
  audit runs as its own job, so a red one cannot hide the Linux tests. The macOS half is
  `notes/30Xc`'s.
- `rul-ci-installs-a-pinned-mise` — **[TYPED]** "we should pin mise, agreed. I suspect we should
  pin *the project*, not CI specifically, but I'm open to pushback." **[CONDUCTOR]** nothing
  named a mise release before; CI now installs one named release. A project file can state only
  a floor, and a floor above the release the human's machines run would stop them until they
  are upgraded, so none was added. The human has not answered that.
- On folding lanes: **[TYPED]** "(Scaffolding changes stay in, history is valuable.)" And, for a
  lane that arrives as a pull request: "ensure it's a type of pull/merge/rebase/integration that
  will cause GH to mark the PR as green/completed when all of this merges into main".
  **[CONDUCTOR]** GitHub marks a pull request merged only when its own head commit is reachable
  from the base, so that lane's commits land unchanged and every other lane is rebased onto
  them, never the reverse.

## § 9-sources

- [A-github-actions-limits-2026] — docs.github.com, "Actions limits"; read by the conductor
  2026-11-30; not archived.
- [A-github-hosted-runners-reference-2026] — docs.github.com, "GitHub-hosted runners reference";
  read by the conductor 2026-11-30; not archived.
- [B-alloytools-issue-352-2026] — github.com/AlloyTools/org.alloytools.alloy, issue 352, "Native
  SAT solvers in 6.2.0 are built without optimization"; read by the conductor 2026-11-30; not
  archived.

## § 10-shards-as-built-and-the-sidecar

2026-11-30, after § 7. What is, is `notes/30Y` § 2.7 and § 3.

### § 10.1-rulings

- The human ruled the balancing and the lock's contents with the builder directly, and
  confirmed them to the conductor afterwards as "All intended and acked." As typed to the
  builder and relayed by it:
  - `rul-the-lock-holds-nothing-that-churns` **[TYPED]** — "I'd prefer the *actual lock* contain
    nothing that churns ... move the *non-results, churn metadata* into a separate, sibling
    file." And, on balancing: "use a combination of heuristics - past runs where available,
    clause-counts as you suggested as a fallback."
  - **[TYPED]** "Commit is judgement material ... I'd say that stays in the actual lock."
  - **[TYPED]** "timings recorded here are *specifically CI-locking timings*, none of this is
    relevant to local/hot-loop alloy tooling."
- `rul-non-decision-metadata-lives-in-the-sidecar` **[TYPED]**, to the conductor — "my intent is
  that all non-decision-driving metadata goes into the sidecar file, incl. the platform
  information from the sibling's work." So the solver build of § 6 is recorded in the sidecar
  beside the platform, and the lock row carries neither.
- `rul-a-unit-is-one-command` — replaces `rul-a-unit-is-a-command-bound-to-its-conjunction` of
  § 7, which the conductor withdrew: the comparison of a conjunction with its lines reads
  results only, and the merge holds every row. **[TYPED]** "Ack your un-ruling of your own rule,
  lol, I don't see it as a correctness issue."
- **[HUMAN]** the first sharded run's comparison with an unsharded pass is waived for any
  document the unsharded pass did not finish.
- **[TYPED]** "There will be a final CI-run when *all of these threads*, in total, land; and that
  will produce a new lock to be promoted." **[HUMAN]** other work proceeds on the folded branch
  meanwhile and does not wait for that lock.

### § 10.2-findings

**[BUILDER]** unless marked.

- `fnd-the-first-sharded-pass-took-a-third-of-the-time` — sixteen shards and a merge, on the
  jar's unoptimized Linux library and before the sidecar: every shard finished, the merge
  refused nothing, and the run took 2 h 14 min end to end. The unsharded official pass over the
  same text was stopped by the six-hour limit of its job, having locked 311 and not 311w
  (+SURE, the conductor read both runs' states).
- Fifteen shards took 8 to 73 minutes and one took 133: it held a book's conjunction and lines,
  four solves of about twenty minutes run one after another under the withdrawn rule, and a law
  that ran to its cap.
- `fnd-clause-count-predicts-time-poorly` — a law of 648,000 clauses ran to the 1800 s cap while
  one of 677,000 took 80 seconds.
- `fnd-sharded-and-unsharded-agree-on-311` — the same 37 rows on both sides, no definite result
  differing, no construction disagreement on either. One row is a timeout on one side only:
  `law_compare_same_is_sound`, 749,000 clauses, finished at 1783 s in the unsharded pass and ran
  past 1800 CPU seconds in the sharded one.
- The merge solves nothing and builds no solver; its parse still loads the jar's native
  libraries, as Alloy lists the solvers it has.
- No key moved under the sidecar change: every key of both documents was the same before and
  after.
- `fnd-the-built-solver-works-on-intel-macos` — on a fresh Intel macOS runner the project's
  usual setup built glucose in about a minute, the adapter mapped only that library, and
  `law_compare_disjoint_is_sound` returned no counterexample in 434 s (one run; no figure for
  the jar's library on that runner). The Intel library is unsigned (~SUSPECT) where the Apple
  silicon one is signed ad hoc; both load. Setup itself took twelve minutes there, nearly all of
  it compiling the hook tool from source, which has no prebuilt Intel macOS binary pinned.
- With the CI-repair, macOS, and solver lanes folded and pushed, every CI job but the assay pass
  was green on Linux, Windows, and macOS (+SURE, the conductor read the run).

## § 11-the-lock-under-the-new-tooling

2026-11-30 and 2026-12-01; the arc's close. **[HUMAN]** the conductor was given `ai/main` and its
push, to fold the lanes, push, and lock; with the lock landed the arc is done.

All +SURE, read or compared by the conductor, over the text the logical-time and runtime-order
sittings of `notes/316` left (37 commands in 311, 106 in 311w).

- `fnd-sharded-and-unsharded-agree-on-every-row` — two official passes over that text, both on
  the solver built from pinned source: one unsharded, one as sixteen shards and a merge. All 143
  rows have the same result on both sides, the two timeouts included, and the same key.
- The unsharded pass took 2 h 53 min. The sharded pass's shards took 6 to 51 minutes, planned
  without a sidecar, and its merge under a minute.
- `fnd-every-law-of-311-answers` — 311's 37 rows: 20 `sat`, 16 `no-counterexample`, and the one
  accepted counterexample, `law_exclusion_readings_agree`. No row is unmeasured. The two
  persistence laws are among the 16, at the cap `316` § 7.4 records.
- 311w's 106 rows: 49 `sat`, 50 `no-counterexample`, five kills that find no world
  (`kill_sparing_is_sound_finishes_entailment` and the four of § 2), and two kills that time out
  at the ceiling on the built solver too: `kill_sparing_is_sound_supplies_parent` and
  `kill_region_disjoint_is_sound_alias_nothing_else`.
- The sharded pass's locks carry no platform, solver build, or timing; each sidecar holds one
  record per locked row, every one `linux` and built from the pins. Those locks and sidecars
  were accepted and committed.
- `fnd-a-linux-lock-matches-by-key-on-windows` — the staged key comparison on the Windows
  workstation found no key differing from the lock CI wrote on Linux.
- `fnd-the-first-wholly-green-run` — the CI run on the commit that carries those locks ended
  green in every job, the assay lane included: the `rust` lane on Linux, Windows, and macOS, the
  audit, sixteen shards, and the merge. With the sidecar's timings to plan from, its shards took
  14 to 36 minutes, and the lane 37 minutes from start to the end of the merge.
- The specification has moved since, so those locks describe earlier text; what the next pass
  owes is `Research/LIVING_STATUS.md`'s to say.

## § 12-the-caps-priced-three-laws-raised-and-the-ceiling-at-two-hours

2026-12-01, a successor conductor (Fable 5.2), the human away for the pricing and present for
the rulings. Every figure is one run on a hosted Linux runner, on the solver built from pinned
source, one child.

### § 12.1-rulings

- **[TYPED]** the remit: "Recent perf improvements may make it reasonable to properly clear
  those up (by extending timeouts to on CI to ensure they solve, now that we have more
  wiggle-room with a 50-minute sharded run instead of a nearly-six-hour run on a
  six-hour-limit-runner; and correspondingly, by removing lowered-scope on lowered-scope items
  so they attempt to find a counterexample at project-standard limits.)"
- **[TYPED]** "I don't have hard numbers on what would be a dealbreaker, so do such work in a
  branch; the goal is *pricing* such confidence-raising against our new budget; I'm not sure
  exactly what I will accept. This part doesn't get merged into main."
- `rul-raise-what-the-prices-make-sure` **[TYPED]**, having read the table of § 12.2 — "apply the
  raisings you are most sure in. I note a solid few that at 5 were clear wins, and maybe a
  couple that deserve raising to 6." And: "raise the timeout globally as appropriate, again,
  your judgement." And: "All directly on main; push so they begin building a new lock with new
  sidecar".
- **[CONDUCTOR]**, under that ruling and acked by no line beyond it:
  - `law_sparing_is_sound` goes from four atoms to six, the document's ceiling.
  - `law_sparing_is_sound_with_a_store_on_the_chain` goes from four atoms and five levels to
    five atoms.
  - `law_unstale_key_refers_as_at_the_probe` loses its cap of three MSites and four instants and
    stays at five atoms.
  - The official tier's ceiling goes from 1800 to 7200 CPU seconds for a command: the slowest
    command it must admit took 3990 s, and one row has varied by about 1.7 times between
    runners.
  - Left as they are: the second sparing command and the persistence law are not raised to six
    (2.5 h and 4 h), `law_exclusion_readings_agree` stays at four, where it returns its
    counterexample, and no kill's scope moves.
- The lock that was accepted before the pricing records one book's five rows as errors
  (`notes/316` § 19) and three commands as timeouts at 1800 s. **[CONDUCTOR]** accepted it with
  the human away, since `notes/316` § 18 and § 19 hold each of those rows and the human's typed
  plan for them; no human line acks that acceptance.

### § 12.2-what-the-pricing-measured

**[CONDUCTOR]**, read first-hand from the reports of the run. The instrument is on a branch
that is not merged: it writes one command's scope clause into a runner's checkout, solves that
command and its twin alone at the official tier, and commits nothing. Its caps were 17400 CPU
seconds and a heap of 12288 MB, so no figure here says that a command fits the tier's 4096 MB.

| command | atoms asked | result | wall | twin |
| --- | --- | --- | --- | --- |
| `law_sparing_is_sound` (written at 4) | 5 | no counterexample | 461 s | 386 s |
| | 6 | no counterexample | 3990 s | 2873 s |
| `law_sparing_is_sound_with_a_store_on_the_chain` (written at 4) | 5 | no counterexample | 1356 s | 933 s |
| | 6 | no counterexample | 9055 s | 2586 s |
| `law_unstale_key_refers_as_at_the_probe` (written at 5, capped) | 5, no cap | no counterexample | 674 s | 144 s |
| | 6, no cap | no counterexample | 14259 s | 668 s |
| `law_disjoint_is_sound_at_unequal_depth` | as written | no counterexample | 2985 s | 52 s |
| `kill_region_disjoint_is_sound_alias_nothing_else` | as written (5) | unsat | 2036 s | |
| | 6 | unsat | 16791 s | |
| `kill_sparing_is_sound_supplies_parent` | as written | unsat | 3442 s | |
| `kill_disjoint_is_sound_identified_in` | 6 | unsat | 7006 s | |
| `kill_same_is_sound_identified_in` | 6 | unsat | 1657 s | |
| `kill_same_is_sound_closes_lends` | 6 | unsat | 351 s | |
| `kill_same_is_sound_root` | 6 | unsat | 219 s | |
| `kill_sparing_is_sound_finishes_entailment` | 6 | timeout at 17400 s | | |

- `fnd-five-atoms-fits-the-old-ceiling` (+SURE of the figures) — each of the three lowered laws
  finishes at five atoms inside 1800 s, the persistence law without its cap.
- `fnd-the-sparing-law-at-six-is-mostly-translation` — of the 3990 s, 2955 s passed before
  solving began; of the second command's 9055 s at six, 2477 s.
- `fnd-the-persistence-law-at-six-is-past-a-hosted-job` (~SUSPECT of the conclusion) — 14259 s,
  where a job is stopped at six hours and a row has varied by 1.7 times.
- `fnd-the-two-timeout-kills-find-no-world` (+SURE of the result, cause not looked for) — the
  two kills that every lock since § 2 records as timeouts are unsatisfiable when given the
  time, and each expects a world. Under the ceiling of § 12.1 the next lock holds them as
  definite results that disagree with their `expect`. No human line reacts to this yet.
- `fnd-the-unsat-kills-stay-unsat-at-six` — the four kills that the lock accepts as
  unsatisfiable at five atoms find no world at six either.
- Not priced, since neither scope nor time is their question: the book of `notes/316` § 19, the
  rule that `notes/316` § 10.1 took out of the fences, and the wide hole of `notes/316` § 4.2.
- The planner reads a re-scoped row's last timing by name, so the first pass after these raises
  is planned from the old, smaller times.

### § 12.3-what-the-kills-that-find-no-world-owe

A kill withdraws the truth of one statement that a law is said to rest on and asks for a world
where the law's conclusion then fails. A world found says the law needs that statement. No
world, at the scope asked, says one of three things: the scope cannot seat the world; another
premise already forces what the statement says, or a hole excludes the world; or the kill's
text asks for the wrong world. It says nothing against the law's own result.

**[TYPED]** "For each item finding of yours that you suspect is *actually* a bad result, that
likely signals design-work is needed, ensure that's notated somewhere so it gets addressed."
**[HUMAN]** analysis goes to the sessions that hold the matter; the human leads each handoff.

All **[CONDUCTOR]**, read from the ledgers named and from the two documents; nothing was run for
this section, and no item is acked.

- `ask-is-the-supplies-parent-kill-starved-of-statements` (~SUSPECT, a defect of the test and no
  design matter) — `kill_sparing_is_sound_supplies_parent` asks at ten statements and five
  levels for a spared world with a store on a read MKey's chain. `312e` § 11.2 found the law's
  own twin for that world unsat at ten statements, counted thirteen in force by hand, and moved
  the law to fourteen; the kill stayed at ten and timed out in every pass until § 12.2. If so,
  it owes fourteen statements, a raise that seats a witness (`plans/30Z` § 2.8). Not measured.
- `ask-what-the-region-law-owes-aliases-nothing-else` (~SUSPECT a real question) —
  `kill_region_disjoint_is_sound_alias_nothing_else` finds no world at five atoms or at six.
  Its sibling over `ClosesLookedUpIn` finds one at five, so the region test's DISJOINT is
  seated there. Either the kill wants more statements than five or six, or no DISJOINT of the
  region test rests on the truth of `:aliases-nothing-else` alone. The second reading bears on
  `316` § 12 to § 14, which replaced the world-scoped-top hole in this law's premise with
  `:identified-in nothing-else`. No ledger explains this kill; it never answered before.
- `ask-what-the-disjoint-law-owes-identified-in` (--WONDER) —
  `kill_disjoint_is_sound_identified_in` is unsat at five, in every lock since `312e` § 17, and
  at six. `312e` § 11.2 explains the kill of the same statement against SAME (the walk reads
  `:identified-in` as a sort match only) and gives no account of this one.
- Held already, each by the ledger named, and unchanged at six atoms:
  `kill_same_is_sound_identified_in` and `kill_same_is_sound_root`
  (`312e:fnd-two-truths-are-never-the-sole-support`); `kill_same_is_sound_closes_lends`, which
  measures the marked reading `312d:enc-one-instance-is-one-atom-for-now`; and
  `kill_sparing_is_sound_finishes_entailment` (`312e:fnd-the-finished-records-truth-never-bears`:
  as mechanized, the record's truth follows from the may-read closure outside the
  one-thing-beneath hole, where `311` prices the premature record as the sparing knife), which
  did not finish at six atoms in 17400 s.

## § 13-other-hardware-weighed-and-turned-down

2026-12-01, a third conductor (Fable 5.2), the human present. Nothing was built or measured for
this section; what the conductor read from the web was search-result excerpts and is graded so.

### § 13.1-what-was-asked

- **[TYPED]** on where the hot loop waits: "*Most* of the local/hot-loop development work seems
  constrained by a single extremely slow law at a given time, usually one that's being evaluated
  for being 'too wide', where the whole point is to see whether it hits timeout."
- **[HUMAN]** two routes to more compute were put for evaluation. The first: the idle machines
  that the human owns, either as a cluster that takes work as CI's shards do, or as one better
  target for solving. The second: a very large rented machine, provisioned for one solve and kept
  for a few more questions.
- **[TYPED]** on what a hot loop asks: "it feels like many hot-loop questions aren't *yet* the
  precise CI-question; they're often feasibility/satisfiability of an approach *at all*, or
  timing questions about how badly a particular question bites, which is still an
  orders-of-magnitude/ranged answer even if the solving-machine is much (ideally a vaguely-known
  factor) faster than the eventual CI".

### § 13.2-what-the-human-read

All **[CONDUCTOR]**, read by the human before the rulings of § 13.3.

- `fnd-one-command-does-not-divide` — a lock bump is many independent commands, which is why
  shards paid. One slow law is one command, and nothing in the toolchain divides it. ~SUSPECT of
  the mechanism the conductor gave, that translation and search each run on one thread: it was
  not read from source and not measured.
- `fnd-the-workstation-has-the-fastest-thread` (~SUSPECT; general benchmarks, not this workload)
  — of the machines offered, the workstation that the work already runs on rates about two times
  the better idle machine on one thread [C-geekbench-browser-processor-pages-2026]
  [C-askgeek-cpu-benchmark-aggregator-2026].
- `fnd-rented-cores-are-wide-not-fast` (~SUSPECT, the same kind of evidence) — the fastest x86
  core that the largest vendor rents rates 4,258 on one aggregator's single-thread mark, against
  about 4,800 for the workstation's class of processor, and it is offered at two virtual
  processors for about twenty cents an hour [C-runs-on-ec2-cpu-benchmarks-2026]
  [C-aws-x8aedz-product-page-2026]. A second vendor's fast line is described only as "3GHz+"
  [C-vultr-pricing-page-2026]. What a large instance sells is width.
- `fnd-a-hosted-runner-is-near-the-workstation` (+SURE of the figures, one run each) — § 6.3's
  own table: one law took 126 s and 136 s on the workstation and 143 s on a hosted Linux runner.
- `fnd-a-parallel-solver-buys-a-small-multiple` (-GUESS of what it would do on these problems) —
  one parallel solver reports 4.7 times on 64 cores, and another a median of two to four times
  over a sequential solver on twelve [C-prs-efficient-parallel-sat-framework-2026]
  [C-schreiber-sanders-scalable-sat-cloud-2022]. It would need a second solver path, it speeds
  search and never translation, and its timeout says nothing of the solver that the locks are
  keyed to (§ 3.1).
- `fnd-four-kinds-of-question` — a command has a verdict, which no machine, solver, or budget
  changes, and a cost, which all three change. Is there a world; is there no world at this
  scope; how does cost grow; will the committed check finish under the project's limit. Only the
  last is bound to CI's runner, solver, and ceiling. The human did not rule on this division;
  asked which kind the present waits are, **[TYPED]** "It varies, I'm not entirely sure."

### § 13.3-rulings

- `rul-parallel-work-goes-to-ci` **[TYPED]** — "At those numbers, CI still rules, because doing the
  parallel work on *actual CI*, if we can't beat it on serial, then gains, 'for free', the correct
  timing data for CI itself - if it does all that work, churns for an hour, and returns
  something, that 'something' now also includes the eventually-necessary data to decide "is this
  test appropriate to encode and lock on", i.e. does it time out within the bounds we've chosen
  for our project, which are tightly coupled to the CI."
- **[HUMAN]** neither route is taken: no cluster, no other target machine, no rented instance.
  **[CONDUCTOR]**, said and not ruled on: a machine with no job time limit and more memory than a
  hosted runner can hold a command that no hosted job can (§ 12.2's persistence law at six
  atoms), which is the one case where other hardware changes what can be asked at all.
- **[TYPED]** on the pricing instrument of § 12.2: "it was built for purpose and not intended to
  be kept; it's probably full of cruft and not well-ruled. i'd review it carefully and tune
  whatever actually goes into main to be a slimmed, purpose-built version. try to make it general
  to the kinds of work the project has been doing."
- **[TYPED]** on the two times that a measured row records: "your subagent(s) may briefly
  investigate splitting the recording into timing-pairs, but don't chase it too far if it's
  difficult. low priority afaic."
- **[TYPED]** on tuning praxis, which is now `.claude/skills/using-alloy/performance.md`: "a
  supplement that is only loaded *after* performance has become a barrier and the human has
  acked; because weaking-for-performance-purposes proactively is a horrible failure-mode to
  avoid." And: "I *do*, however, want future agents aware that these options exist and have been
  tabled, so that if we're in the middle of something important and about to make a painful
  correctness/safety decision due to performance, they can re-raise a tabled item that might get
  us over the finish-line in that goal-at-the-time."

### § 13.4-sources

Each was read by the conductor on 2026-12-01 as a search-result excerpt only, and none is
archived.

- [C-geekbench-browser-processor-pages-2026] — browser.geekbench.com, processor pages.
- [C-askgeek-cpu-benchmark-aggregator-2026] — askgeek.io, a processor page that quotes PassMark's
  single-thread mark and the mark of the top desktop part.
- [C-runs-on-ec2-cpu-benchmarks-2026] — runs-on.com, "Fastest AWS EC2 Instances (CPU Benchmark)".
- [C-aws-x8aedz-product-page-2026] — aws.amazon.com, "Amazon EC2 X8aedz instances".
- [C-vultr-pricing-page-2026] — vultr.com, the pricing page.
- [C-prs-efficient-parallel-sat-framework-2026] — dl.acm.org, "PRS: An Efficient Parallel SAT
  Framework", abstract.
- [C-schreiber-sanders-scalable-sat-cloud-2022] — arxiv.org, "Scalable SAT Solving in the Cloud",
  one table.

## § 14-where-a-solve-runs-on-the-workstation-and-what-it-is-made-of

2026-12-01, the same conductor. A builder (Opus) measured one workstation under Windows, with the
jar's own glucose, changing nothing. **[HUMAN]** the measurement was allowed as cheap to check;
the human read its findings and said that they may be ledgered.

### § 14.1-findings

- `fnd-windows-already-runs-the-solver-on-fast-cores` **[BUILDER]** (+SURE for quiet runs) — the
  workstation has fast cores and small ones. With no affinity set, the busiest processor was a
  fast core in 96 to 99 percent of one-second samples. No affinity mask and no priority class
  beat the default by more than the noise between runs: three quiet default runs took 133.6 to
  139.3 s, two on the fast cores alone 138.8 and 139.6 s, and two at High priority 132.6 and
  133.8 s. On the small cores alone, translation took about twice as long (197 s against about
  100 s). Nothing was changed for it.
- `fnd-translation-is-most-of-a-solve-now` **[BUILDER]** (+SURE for the law measured, by stack
  samples and by the runner's own event; ~SUSPECT of the whole specification, from two laws) —
  `law_unstale_route_is_untouched` spent 95 to 112 s in translation and 35 to 48 s in search.
  `law_lifecycle_rule_invalidates_only_what_the_token_rule_invalidates` spent all of its 62 s in
  translation. The "about 20 s of translation" of § 4.1 described an earlier text.
- `fnd-ci-is-slower-at-translation-than-at-search` (~SUSPECT, one run each) — the law that is all
  translation took 133 s in CI's sidecar and 62 s on the workstation. The law of § 6.3, measured
  when search was most of it, took 143 s in CI and 126 to 136 s on the workstation.
  **[CONDUCTOR]** so the statement of § 13.2 that a hosted runner is near the workstation holds
  for search and not for translation.
- **[CONDUCTOR]** what follows for § 13: a solver that searched faster, or in parallel, would
  touch about a quarter of the first law's time. The remedies that bear on the present text are
  the ones that make less to translate.
- **[BUILDER]**, in passing: the heavy-work lock file named a holder that no longer ran, and the
  runner took it over. Background load on the workstation slowed some runs by 7 to 17 percent,
  and the solving thread's CPU time rose with the wall time.

### § 14.2-rulings-on-the-conduct-of-this-arc

- **[TYPED]** on moving the one tuning sentence of `plans/30Z` § 2.8 behind the gate of § 13.3:
  "30Z is fine for now".
- **[TYPED]** on the pricing workflow's dispatch, which GitHub offers only for a workflow file on
  the default branch: "I'll handle `main` after your builder lands, inform me when ai/main is
  prepared".
- **[TYPED]** "you may push to non-main (or ai/main, for now) branches for this arc; CI is yours
  to experiment with (but not your builder's, the blanket permission is Fable-only for now,
  builders continue to get narrow, locked remits as always)".

## § 15-the-resolutions-through-state-build-made-to-solve

2026-12-01 to 12-02, a Fable 5.2 conductor on `ai/r31-identity-resolution-as-state`, the human
away after setting the remit. The build is the one that `notes/316b` § 8 and § 9 record: a
MResolution is a vouched fact, and invalidation is that fact not surviving. At the start of this
section no command of that build had a result. Everything below is **[CONDUCTOR]** unless marked,
and none of it is acked. Each timing is one run.

### § 15.1-the-remit

- **[TYPED]** "it doesn't sound like a good idea to stack any more *design-intent* changes on top of
  a base that isn't solving. I'm tuning your remit a bit: focus on the items that are *shaky* due
  to performance, encoding, and so on."
- **[TYPED]** "Your first and only priority is correctness. Do your very best not to bend *design
  intent* in your work". **[HUMAN]** each re-encoding is checked twice and three times for a
  change that weakens or strengthens the meaning while it looks like no change.
- **[TYPED]** "You have both the local machine, as well as CI via the new tooling, to experiment and
  time things." And: "there are many fewer ways to make it faster while retaining all the
  important properties."
- **[TYPED]**, a stretch goal: "some of my recent rulings may be implemented, but not fully
  falsified"; "try not to mint infinite new performance-work by also then introducing new tests
  that don't solve".
- **[TYPED]** on where this is ledgered: "you may use the alloy-perf ledger instead of the current
  design-work ledger, if most of your improvements remain design-work-noop."

### § 15.2-what-was-wrong-and-what-was-changed

- `fnd-the-build-was-bound-by-translation` (+SURE) — at the committed text,
  `law_a_surviving_resolution_is_unaffected` at six atoms and nine statements was still
  translating at 600 CPU seconds on the workstation, and took 1204 s of translation on CI
  against 162 s of search. The five kills of the persistence law took 300 to 480 s on CI, each
  nearly all translation.
- `fnd-a-function-of-no-argument-is-translated-once` (+SURE of the measurement; ~SUSPECT of the
  mechanism, read from the names of two fields in the pinned jar and not from its source) —
  Alloy keeps the translation of a function that takes no argument and reuses it at each call;
  a function with an argument is translated again at each call. So `312d` § 10's "the only
  sharing device is a table field defined by a fact" does not hold for the pinned jar. A
  relation that tabulates a function for every argument, read back by a join, is therefore a
  sharing device that adds no fact, no signature, and no free relation.
- The first change, "(AI dsn re) Tabulate the spread, the writesets, and the region answers once,
  so that the survival laws translate; ask the exclusion readings at twelve statements": six
  functions of no argument in `311:2.6` and `311:2.9` (the spread of rule 2 and rule 4 with and
  without the exclusion, the two writesets, the region test's answers), and five call sites that
  read them. No definition's body changed otherwise.
- The second change, "(AI dsn re) Define the walk and compare tables as functions, so that a
  command which reads neither does not translate them": the signature `Tables`, its two fields,
  and its two defining facts become two functions of no argument with the same names. `312d`
  § 9 priced those facts at about 17 s for every command.
- How each change was held to its meaning. The old bodies were kept under other names in a
  scratch copy of the compiled modules, and a check asked that old and new agree for every
  MSite, every vouched fact, and every pair of MKeys: the answers, the spread, both writesets,
  and both undisturbed relations at four atoms and nine statements; the writesets again at
  five; the two tables against the fact-defined fields at five. No counterexample in any. Seven
  runs at five atoms show that the worlds those checks matter for exist there (a spread beyond
  the seed; the exclusion biting; the region test deciding a write and a read against
  `compare()`; a fact undisturbed past a real writeset; a fact disturbed with no ⊤; the two
  readings differing). The compiled specification was then compared with the scratch modules
  line for line. The argument that does not rest on scope: each table is the set of the answers
  of a total function, read back by a join on the same arguments, so the two forms are one
  expression.
- `fnd-nothing-reads-the-universe` (+SURE, by search of the compiled modules) — removing the atom
  of `Tables` changes no command, since no definition reads `univ` or `iden` and every count is
  over levels.

### § 15.3-a-result-that-the-build-had-moved-for-want-of-room

- `fnd-the-exclusion-readings-law-was-starved` (+SURE) — `law_exclusion_readings_agree` is a
  question whose recorded answer is its counterexample (`312ch` item 11). On the build as
  committed it returned none at its ten statements, on CI and on the workstation, under the old
  encoding and the new. A spared fact now needs a MResolution for each level of each marked
  read, so a world where the two readings disagree no longer fits in ten. The counterexample
  returns at eleven, twelve, fourteen, and sixteen. The law is now asked at twelve, and its
  Scope paragraph says why. A raise; nothing lowered.
- What this says of method: a build that makes every world cost more statements can turn a
  recorded red green by starvation, and a premise twin does not catch it where the twin asks
  for less than the counterexample needs.

### § 15.4-measured-on-ci-after-the-changes

Each row is CI's pricing lane over the committed text, the official tier's caps, one run.

- Every command of both documents but two has a definite result, and each of those finished in
  under an hour; before the changes several took twenty to eighty minutes or did not finish.
- Every result agrees with what the lock of `ai/main` accepts for the same command, or with what
  `notes/316b` § 9 expects of a command that the build added or restated: twenty-one laws with
  no counterexample; the two counterexamples that the lock accepts (the exclusion readings, and
  the region law at twelve statements); each premise twin satisfiable; each kill and hole
  witness satisfiable but the five that `notes/316c` explains and the finished-record kill of
  `312e` § 16.
- The slow ones, as translation then search: `law_sparing_is_sound` 70 s and 448 s;
  `law_sparing_is_sound_with_a_store_on_the_chain` 51 s and 2748 s;
  `law_disjoint_is_sound_at_unequal_depth` 5 s and 1821 s;
  `law_a_surviving_resolution_is_unaffected_among_twelve_statements` 34 s and 509 s; the alias
  kill 8 s and 2067 s. A law that reads no table translates in about 2 s.
- The sixteen books of `311w` were solved on the workstation at the gate tier, each MSite and
  each book's run: all as the lock has them.
- Not definite, both bound by search:
  - `law_unstale_key_refers_as_at_the_probe`, five atoms and thirteen statements: translated in
    30 s, no answer in 7200 CPU seconds. Its twin is satisfiable in 6 s.
  - `kill_sparing_is_sound_supplies_parent`: translated in 15 s, no answer in 7200 CPU seconds.
    The lock of `ai/main` holds it as finding no world.

### § 15.5-how-the-persistence-law-costs

- At five atoms, the search time by statements: nine, 118 s (and the twin has no world); eleven,
  2996 s (the twin satisfiable); thirteen, more than 7200 s. At thirteen statements with one
  kind capped: three instants, 4547 s; four instants, more than 7200 s; three MSites, more than
  7200 s; three MKeys, 2334 s. At six atoms and thirteen statements, more than 7200 s with 93 s
  of translation. Each capped run is a measurement of growth and no command of the
  specification.
- `fnd-a-one-step-form-is-no-cheaper` (one run, the workstation) — the law restated for one
  MExecution, with the conclusion at the instant before as its hypothesis, translated in 22 s
  and had no answer in 560 s, as the whole law had none. The restatement of
  `performance.md` for a recursive law is therefore not tried further here.
- Applied, "(AI dsn new) Ask the persistence law a second time at eleven statements, where it
  finishes; the command at thirteen stands": a second command and twin at five atoms and eleven
  statements. Each world of eleven statements is a world of thirteen, so the second command
  claims nothing new and lowers nothing; it gives the law one definite row. The first command
  is as written and is owed a result.
- Open, for the human: the law at thirteen statements needs more than the official tier's
  budget, or a ruling that eleven is its scope. Asked of CI and not yet answered when this was
  written: the same command under 17500 CPU seconds.
- Answered since, one run on CI under 17500 CPU seconds and an 8192 MB heap: the law at five
  atoms and thirteen statements has no counterexample, after 41 s of translation and 15473 s of
  search, and its twin is satisfiable. So the law holds at its written scope, and the official
  tier's 7200 CPU seconds is what it does not fit; a hosted job's 18000 s holds it with little
  margin. `kill_sparing_is_sound_supplies_parent` had no answer under the same 17500 s.

### § 15.6-three-books-for-rulings-that-had-no-falsifier

"(AI dsn new) Pin three worlds that no book held: a root id nobody vouched, the flag withheld
from a vouched name, and a name stale through a second lookup". Each is a pinned book of `311w`,
solved on the workstation in under a minute, every MSite with no counterexample and the book's
run satisfiable. Each was then killed by hand in a scratch copy: one definition changed, and the
book's last or middle MSite returned a counterexample.

- `311w:2.6.6-a-book-two-volumes-and-nobody-vouches-the-id` — for `316b` § 2.1 ("roots lose their
  free pass") and for what `316b` § 8.4 acked for now, that an unvouched MResolution is dead
  after a command. An MSite that writes nothing invalidates the id too. Killed by removing the
  first case of invalidation.
- `311w:2.6.7-a-book-two-volumes-without-the-flag` — for `316b` § 8.2 (the flag sits in
  survival). Killed by removing the flag from survival.
- `311w:3.3.3-a-book-a-name-stale-through-a-second-lookup` — for `316b` § 7.2 (the chain through
  reads). The write is DISJOINT from the name and from what the name's own MResolution marks,
  and the name is stale through the MResolution that it reads through; a sibling's fact is
  spared. Killed by making a fact read through nothing.
- Not written, since each would pin a design that nobody ruled: a book for a ring of two
  MResolutions, and a book for a writer whose own entry is stale beyond the one `311w:3.6.3`
  holds.
