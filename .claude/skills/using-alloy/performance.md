# When cost blocks the work

Companion to `SKILL.md`. Read it only when the cost of a command is what blocks the work and the
human has said that performance is now the subject (to you, or in the brief you were given).
Until then the whole answer to a slow command is `SKILL.md`'s: report the timeout with its size,
and ask. The gate exists because a claim weakened for cost, before cost is a proven barrier, is
the failure this skill most wants to prevent.

## What cost may never do

- **Cost never lowers a claim.** A smaller scope, a cap on one signature, a dropped conjunct, a
  narrower premise, a new fact, a field with fewer atoms to range over: each removes worlds that
  the solver could have used against the claim, and each needs the human's approval of that one
  change. An approved change is on the one command that does not finish, never on a scope that
  other commands share, with its reason beside it; a premise twin that goes unsatisfiable means
  that it went too far.
- **Cost never argues a design.** The checker serves the design, so "the solver cannot finish
  this" is no reason for or against a design option. A ruled statement whose encoding does not
  finish stays in the specification as normative prose, with a sentence that the mechanical text
  does not hold it (`Research/notes/316-identity-sittings-ledger` § 10 holds one).
- **An encoding change moves nothing.** Keep the old body under a new name, `check { old iff new }`
  at the working scope, and run the premise twins and one kill again. A recorded result that
  moves is a finding about the change.
- **Remedies have an order.** More time for that one command, where claim and text both stay
  whole; then a cheaper encoding of the same statement; a smaller claim last, as a question.

## Diagnose first

A command has a verdict and a cost. The verdict is a fact about the model, the formula, and the
scope, and no machine, solver, or budget changes it. The cost also depends on the encoding, the
solver, and the machine. A timeout is no verdict and one measurement of cost. So ask which of
four questions the wait is for:

- `kind-is-there-a-world` — a `run`, a twin, a kill, a hunt for a counterexample. An instance
  proves itself: evaluate it against the committed model, whatever found it.
- `kind-is-there-no-world` — the same answer on every machine and from every sound solver. Steer
  by it; the committed check derives it again.
- `kind-how-does-cost-grow` — a ratio between runs on one machine. Times from two machines do not
  compare.
- `kind-will-the-committed-check-finish` — only the machine, solver, and limit that define
  "finishes" answer it. Elsewhere you get a factor, and it differs by phase and from run to run
  (`Research/notes/316a-alloy-checking-speed-ledger` § 4.1, § 12.1); near the limit, measure where
  the limit is defined.

Only the fourth kind is bound to the committed solver and the shared limit. Then find where the
time goes, on the one command and its premise twin (a twin's cost is its own):

- **Phase.** Translation turns the model into clauses; search is the solver's work on them. A
  command bound by translation gains nothing from a solver or from more search time. One law
  here at six atoms spent 2955 of its 3990 s before search began (`316a` § 12.2).
- **Size.** The primary variables are the honest size of the translation. The clause count
  predicts search time poorly: 648,000 clauses ran to a limit of 1800 s here where 677,000 took
  80 s (`316a` § 10.2).
- **Growth.** One more atom took a law here from 461 s to 3990 s (`316a` § 12.2). A curve says
  more about a wider claim than one timeout does.

Where cost comes from:

- Scope, bitwidth, and arity. Cost grows faster than linearly in scope and bitwidth and steeply
  in arity: a field of arity n may need on the order of two to the n-squared booleans. The
  encoder refuses a relation whose domain size to the power of its arity exceeds a 32-bit
  integer, which for a relation four wide is any universe above 215 atoms
  (`Research/notes/316-identity-sittings-ledger` § 19). Every atom counts, the named atoms of
  other tests included, and a `var` relation carries one hidden extra column.
- A `univ`-typed field defeats the type-based bounding; remove it first.
- Every command carries every fact and signature of everything it opens, whether or not its
  formula mentions them. One fact here that fills a derived relation for every pair cost each
  command about twenty seconds of translation
  (`Research/notes/313-performance-and-readability-plan-for-the-identity-specification` § 1.1).
  Scoping unrelated signatures to zero bought five to ten percent (§ 1.5), and is a bound that
  the claim then carries.
- Closures taken for each pair, subset-quantified statements, and integers. Prefer an encoding
  that walks a chain once.

## Remedies that keep the claim

Try each on one command and measure before and after. For a command bound by search, ask for
time first; for one bound by translation, look first at its universe. In this repository an edit
under `specs/` is the human's to authorize, so propose a remedy with its measurement. "Untried
here" means that this repository has not measured it.

- `remedy-ask-for-time-with-the-measurement` — changes no text: a higher budget for that one
  command, where the limit is defined. Bring the phase, the size, the growth, and the measured
  cost at the scope you want. The limit for one command here went from 1800 to 7200 CPU seconds
  on such a measurement (`Research/notes/316a-alloy-checking-speed-ledger` § 12).
- `remedy-shrink-the-universe-not-the-claim` — take out atoms that the command cannot use, such
  as named atoms that other tests declared. One scenario here went from 71 named words to 9 and
  translated where the encoder had refused it
  (`Research/notes/316c-the-kills-that-find-no-world-and-two-laws-starved-of-statements` § 7). An
  atom is also a value: where a field that the command leaves free ranges over the domain you
  shrank, the claim is smaller. Check every free field first.
- `remedy-a-second-command-of-another-shape` — when one kind needs depth, keep the command and add
  a second whose scope is deep in that kind and shallower in the rest. Nothing is lowered, and
  neither result speaks for the other. Eight laws here, asked again at five atoms and twelve
  statements, each ran in under three minutes, and two returned counterexamples that six atoms
  of every kind had no room for (`316c` § 2).
- `remedy-split-by-cases-and-check-the-cover` — several checks, each with a case condition in its
  premise and its own satisfiable twin, and one more check that the cases cover every world; the
  cover check is what keeps the split from being a silent narrowing. Untried here.
- `remedy-induct-on-one-step` — for a behavioural model, an invariant checked at one and two
  steps in place of a trace check; `examples.md` has the refactor and its measurement.
- `remedy-restate-a-recursive-law-for-each-rule` — below. Untried here.

### A recursive law, restated for each rule

For a law over the result of a recursive definition (a walk, a closure, a table that rules fill)
whose cost is in computing that result. One check for each rule: given that the answers the rule
consumes are right, the answer it produces is right whenever the rule's own statement is true. A
step check computes no table.

```alloy
sig Thing { within : lone Thing }
sig Key { refers : one Thing }
sig SaysHolds { outer, inner : one Key }          -- a statement: the inner thing sits directly in the outer

pred isTrue [s : SaysHolds] { s.inner.refers.within = s.outer.refers }
pred answerIsRight [x, y : Key] { x.refers in y.refers.^within }

fun said : Key -> Key { { x, y : Key | some s : SaysHolds | s.outer = x and s.inner = y } }
fun derived : Key -> Key { ^said }                -- the least table: said pairs, closed under chaining

-- The whole law computes the table.
assert whole_law {
   (all s : SaysHolds | isTrue[s]) implies all x, y : Key | x -> y in derived implies answerIsRight[x, y]
}
check whole_law for 5 expect 0
run whole_law_premise { (all s : SaysHolds | isTrue[s]) and some derived - said } for 5 expect 1

-- The step form has one check for each rule and computes no table.
assert step_said { all s : SaysHolds | isTrue[s] implies answerIsRight[s.outer, s.inner] }
assert step_chained {
   all x, y, z : Key | (answerIsRight[x, y] and answerIsRight[y, z]) implies answerIsRight[x, z]
}
check step_said for 5 expect 0
check step_chained for 5 expect 0
run step_chained_premise { some disj x, y, z : Key | answerIsRight[x, y] and answerIsRight[y, z] } for 5 expect 1
run kill_step_said { some s : SaysHolds | not answerIsRight[s.outer, s.inner] } for 5 expect 1

-- What the steps do not reach: a table that the rules close and that is not the least one.
run a_closed_table_can_hold_a_wrong_answer {
   all s : SaysHolds | isTrue[s]
   some table : Key -> Key {
      said in table
      table.table in table
      some x, y : Key | x -> y in table and not answerIsRight[x, y]
   }
} for 5 expect 1
```

- The steps give the whole law only through an induction over derivations, argued on paper. It
  holds for the least table, where every answer has a finite derivation, and says nothing of a
  table that is merely closed under the rules; the last run shows one with a wrong answer in it.
  So show separately that the encoded table is the least one, and let a step assume of the
  answers it consumes only what the law concludes.
- Keep the whole law as a bounded check beside the steps, at the widest scope where it finishes.
  Moving it to a smaller scope than it had lowers a claim.
- Say in normative prose, beside the checks, that the composition is argued and not checked
  (`Research/notes/313a-cut-plan-review-adjudication` § 2.10, § 3).

## Tabled options: raise them again before a claim is lowered

Each was weighed and set aside for a stated reason; none is forbidden. When cost is about to
force a decision against correctness or safety (a bound lowered, a law left unasked, a ruled
statement kept out of the mechanical text), name the option that could avoid it, say what it
costs and what is unmeasured, and let the human choose.

- `tabled-defining-facts-as-named-premises` — a fact whose only work is to define a derived
  relation becomes a named predicate that only the commands reading the relation state as a
  premise. Commands that read no such relation fell here from 17 to 30 s down to 1 to 9 s, with
  no definite verdict moved
  (`Research/notes/314-what-the-ordering-run-established-for-the-identity-specification` § 5).
  It is sound for a `check`. A `run` that reads the relation and omits the premise is satisfied
  by a garbage relation, and nothing mechanical finds such a run; the option waits on that guard
  (`Research/notes/316a-alloy-checking-speed-ledger` § 2).
- `tabled-narrower-result-keys` — a recorded result keyed by what its command depends on, not by
  its whole document, so that an added law or test re-solves only its own rows. It shortens the
  edit loop and takes nothing off a pass from scratch (`316a` § 4.2).
- `tabled-a-budget-that-no-machine-changes` — a budget counted in solver work and not in seconds,
  so that the fourth kind of question can be asked on any machine, for the search phase
  (`Research/notes/30Y-assay-design-tier-models-in-alloy` § 3.1).
- `tabled-another-solver-for-exploration` — an external or parallel solver, for the first two
  kinds of question only. It speeds search and never translation, its timeout says nothing of
  the committed check, and its results cannot enter a record keyed to the committed solver
  (`316a` § 3.1).
- `tabled-narrower-derived-relations` — lower the arity of the widest derived relations. Set aside
  as invasive (`Research/notes/316-identity-sittings-ledger` § 19).
- `tabled-separately-checked-parts` — a part checked alone has not been checked, since every fact
  and signature bears on every command. Worth another look only where parts depend on one
  another in one direction
  (`Research/notes/313-performance-and-readability-plan-for-the-identity-specification` § 4).
- `tabled-other-hardware` — owned machines, a cluster, and a large rented machine were turned
  down: none divides one command, and a measurement taken off the shared runner must be taken
  again on it. The case that stands apart is a command that no hosted job can hold for want of
  time or memory (`316a` § 13). A paid runner was to be considered only for a single use (§ 8).
