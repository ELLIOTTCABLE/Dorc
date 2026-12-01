# When cost blocks the work

Companion to `SKILL.md`. Read it only when both of these hold: the cost of a command is what
blocks the work, and the human has said that performance is now the subject (to you, or in the
brief you were given). Until both hold, the whole answer to a slow command is the rule in
`SKILL.md` (Scope and cost): report the timeout with its size, and ask.

The gate is deliberate. A claim weakened for cost, before cost is a proven barrier, is the failure
this skill most wants to prevent. Performance serves correctness here and never the reverse: a
command that finishes sooner leaves more of the budget to the search that tries to break the
claim (`Research/notes/316a-alloy-checking-speed-ledger` § 1).

## What cost may never do

- **Cost never lowers a claim.** A smaller scope, a cap on one signature, a dropped conjunct, a
  narrower premise, a new fact, a field with fewer atoms to range over: each removes worlds that
  the solver could have used against the claim. None is made to fit a time or memory limit
  without the human's approval of that one change. Where the human approves, the change is on the
  one command that does not finish and never on a scope that other commands share, the reason is
  written beside it, and a premise twin that goes unsatisfiable means that it went one step too
  far.
- **Cost never argues a design.** "The solver cannot finish this" is not a reason for or against a
  design option. The design is ruled on its own grounds, and its encoding is found afterwards:
  the checker serves the design, and a design shaped to finish is one that the instrument chose.
  A ruled statement whose encoding does not finish stays in the specification as normative prose,
  with a sentence that the mechanical text does not hold it. It is not removed, and it is not
  bent to fit. `Research/notes/316-identity-sittings-ledger` § 10 holds one such case.
- **An encoding change moves nothing.** Keep the old body under a new name, `check { old iff new }`
  at the working scope, then run the premise twins and one kill again. Every recorded result
  stays as it was. A result that moved is a finding about the change, never noise.
- **Remedies have an order.** First, more time for that one command, where the claim and the text
  both stay whole. Then a cheaper encoding of the same statement. A smaller claim is last, and it
  is a question for the human, never an edit.

## Sort the question before you spend anything

A command has a verdict and a cost. The verdict is a fact about the model, the formula, and the
scope; no machine, solver, or budget changes it. The cost is a fact about those three and also
about the encoding, the solver, and the machine. A timeout is no verdict, and it is one
measurement of cost. Four kinds of question follow, and each allows different shortcuts:

- `kind-is-there-a-world` — a `run`, a premise twin, a kill, a hunt for a counterexample. The
  answer is an instance, and an instance proves itself: evaluate it against the committed model
  and it is a witness, whatever found it and however long that took.
- `kind-is-there-no-world` — "no counterexample at this scope". The answer is the same on every
  machine and from every sound solver, and it rests on that solver's search. Steer by it; the
  committed check derives it again with the committed solver.
- `kind-how-does-cost-grow` — what one more atom, one more statement, or another encoding costs.
  The answer is a ratio between runs on one machine. Take the whole curve in one place: times
  from two machines do not compare (one law here took from 126 s to 434 s across five set-ups of
  machine and system, an optimized solver in each;
  `Research/notes/316a-alloy-checking-speed-ledger` § 6.3 and § 10.2).
- `kind-will-the-committed-check-finish` — whether this exact command finishes under the
  project's limit. Only the machine, the solver, and the limit that define "finishes" answer it.
  A measurement taken elsewhere answers through a factor, and the factor is not one number: one
  runner here, whose solver library was built without optimization, searched seven times slower
  than the workstation while its translation took the same time (`316a` § 4.1), and one row has
  varied about 1.7 times between like runners (§ 12.1). Far from the limit a factor is enough.
  Near the limit, measure where the limit is defined.

Ask which kind the wait is for before you choose a remedy. Only the fourth kind is bound to the
committed solver and the shared limit. Do not carry its restrictions into the other three, and do
not carry their freedoms into it.

## Find where the time goes

- Run the one command, with its premise twin. A twin's cost is its own: here one law took 2985 s
  beside a twin of 52 s, and another 9055 s beside 2586 s (`316a` § 12.2).
- Read the phase. Translation turns the model into clauses; search is the solver's work on them. A
  command that spends its time in translation gains nothing from a solver or from more search
  time; its remedy is in the encoding and in the universe. One law here at six atoms spent 2955 of
  its 3990 s before search began (`316a` § 12.2).
- Read the size, and know what it predicts. The primary variables are the honest size of the
  translation; variables and clauses follow from them. The clause count predicts search time
  poorly: here 648,000 clauses ran to a limit of 1800 s where 677,000 took 80 s (`316a` § 10.2).
- Measure growth, not a point. One more atom took a law here from 461 s to 3990 s (`316a` § 12.2).
  A curve says more about a wider claim than one timeout does.

## Where cost comes from

- Scope, bitwidth, and arity. Cost grows faster than linearly in scope and in bitwidth, and
  steeply in relation arity: a field of arity n may need on the order of two to the n-squared
  booleans, and arity above three is rarely worth it.
- The universe has a hard edge. The encoder refuses a relation whose domain size to the power of
  its arity exceeds a 32-bit integer; for a relation four wide that is any universe above 215
  atoms (`Research/notes/316-identity-sittings-ledger` § 19). Every atom counts, the named atoms
  of other tests included, and a `var` relation carries one hidden extra column.
- A `univ`-typed field defeats the type-based bounding and is the first thing to remove from a
  slow model.
- Every command carries every fact and every signature of everything it opens, whether or not its
  formula mentions them. A fact that fills a derived relation for every pair is the plainest
  case: one such fact here cost each command about twenty seconds of translation, and a law that
  never read the relation took 20.9 s with the fact and 1.4 s without it
  (`Research/notes/313-performance-and-readability-plan-for-the-identity-specification` § 1.1).
- Also look at closures taken for each pair, subset-quantified statements, and integers.

## Remedies that keep the claim

Try each on one command, prove it with `old iff new` where it rewrites a definition, and measure
before and after. The phase picks where to start: for a command bound by search, ask for time
first; for one bound by translation, look first at its universe and at the facts that define
derived relations. "Untried here" means that this repository has no measurement of it. In this
repository a remedy that edits a specification is an edit under `specs/`, which the human
authorizes; propose it with its measurement.

- `remedy-ask-for-time-with-the-measurement` — the preferred remedy changes no text: a higher
  budget for that one command, where the limit is defined. Bring the phase, the size, the growth
  ratio, and the measured cost of the command at the scope you want. On such a measurement the
  limit for one command here went from 1800 to 7200 CPU seconds and three laws went to wider
  scopes (`Research/notes/316a-alloy-checking-speed-ledger` § 12).
- `remedy-shrink-the-universe-not-the-claim` — take out atoms that the command cannot use: named
  atoms that other tests declared, words that this scenario never spells. One scenario here went
  from 71 named words to 9 and then translated where the encoder had refused it
  (`Research/notes/316c-the-kills-that-find-no-world-and-two-laws-starved-of-statements` § 7).
  The edge: an atom is also a value. Where a field that the command leaves free ranges over the
  domain you shrank, the solver has fewer values to use, and that is a smaller claim. Check every
  free field first.
- `remedy-a-second-command-of-another-shape` — when one kind needs depth, do not raise every
  signature together. Keep the command, and add a second whose scope is deep in that kind and
  shallower in the rest. Nothing is lowered, since the first command stands. The two scopes do not
  compare, and neither result speaks for the other. Eight laws here, asked again at five atoms
  and twelve statements, each ran in under three minutes, and two returned counterexamples that
  six atoms of every kind had no room for (`316c` § 2).
- `remedy-walk-once-not-for-each-pair` — prefer an encoding that walks a chain once over one that
  takes a closure for each pair. Untried here as a measured change.
- `remedy-a-defining-fact-becomes-a-named-premise` — a fact whose only work is to define a
  derived relation becomes a named predicate, and only the commands that read the relation state
  it as a premise. For a `check` this is sound: without the premise it is asked about more
  worlds and can only go redder. For a `run` it is a trap: a twin, a kill, or a witness that
  reads the relation and omits the premise is satisfied by a world whose relation is garbage, and
  nothing mechanical finds such a run. Measured here on scratch copies: commands that read no
  such relation fell from 17 to 30 s down to 1 to 9 s, and no definite verdict moved
  (`Research/notes/314-what-the-ordering-run-established-for-the-identity-specification` § 5). It
  buys nothing for a command that does read the relation. It is tabled; see the last section.
- `remedy-restate-a-recursive-law-for-each-rule` — below, with its example.
- `remedy-split-by-cases-and-check-the-cover` — the law becomes several checks, each with a case
  condition in its premise, and one more check that the cases cover every world. The cover check
  is what keeps the split from being a silent narrowing, and each case needs its own satisfiable
  twin. Untried here.
- `remedy-name-the-witness` — where a law says "for every … there is some …" and the "some"
  ranges over a set or a relation, the solver refuses the shape (the last entry of the catalogue
  in `SKILL.md`). Name the witness by a function, and the law becomes first-order. The named form
  is the stronger claim: when it goes red, the function may be wrong while the law is still true.
  Untried here.
- `remedy-induct-on-one-step` — for a behavioural model, an invariant checked as `init` and one
  preserved step, at one and two steps, in place of a trace check. `examples.md` has the refactor
  with its measurement. A counterexample to the step may be an unreachable state; strengthen the
  invariant, and do not lower the claim.

### A recursive law, restated for each rule

Use it when a law quantifies over the result of a recursive definition (a walk, a closure, a
table that rules fill) and its cost is in computing that result. The law is restated as one check
for each rule: given that the answers the rule consumes are right, the answer the rule produces
is right whenever the rule's own statement is true. A step check reads one rule and computes no
table.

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

What the steps give, and what they do not:

- The steps give the whole law only through an induction over derivations, and that induction is
  an argument on paper. It holds for the least table, where every answer has a finite derivation.
  It says nothing of a table that is merely closed under the rules, where two answers can support
  each other in a circle; the last run above shows such a table with a wrong answer in it. So the
  encoding of the table itself must still be shown to be the least one.
- Keep the whole law as a bounded check beside the steps, at the widest scope where it finishes.
  The steps extend confidence past that scope; they do not replace the check. Moving the whole
  law to a smaller scope than it had is lowering a claim, and it is the human's to approve.
- A step check assumes exactly the law's own conclusion for the answers it consumes, and nothing
  stronger. A shorter premise list is a stronger check.
- Say beside the checks that the composition is argued and not checked, in normative prose.

This form was reviewed for the identity specification and is untried there
(`Research/notes/313a-cut-plan-review-adjudication` § 2.10 and § 3).

## What does not help

- `no-help-from-analyzer-options` — solver, symmetry, decomposition, and overflow settings are not
  an author's lever. `SKILL.md` forbids citing an option in a fix, and where recorded results are
  keyed to the solver and its options, a result under other settings cannot be recorded.
- `no-help-from-zeroing-unrelated-signatures` — measured here at five to ten percent
  (`Research/notes/313-performance-and-readability-plan-for-the-identity-specification` § 1.5),
  and a signature scoped to zero is a bound that the claim then carries.
- `no-help-from-checking-a-part-alone` — every fact and signature bears on every command. A part
  checked alone has not been checked, and a signature added above it can change a result below
  (`Research/notes/313a-cut-plan-review-adjudication` § 2.4).
- `no-verdict-from-another-solvers-timeout` — a solver other than the committed one may answer the
  first two kinds of question. Its timeout answers nothing about the committed check.

## Tabled options: raise them again before a claim is lowered

Each option below exists, was weighed, and was set aside for a stated reason. None is forbidden.
When cost is about to force a decision against correctness or safety (a bound lowered, a law
left unasked, a ruled statement kept out of the mechanical text), name the tabled option that
could avoid it, say what it costs and what is unmeasured, and let the human choose. Each entry
gives the general idea first; the pointer is to this repository's record of it.

- `tabled-defining-facts-as-named-premises` — the remedy above. It waits on a guard that finds
  every `run` that reads a derived relation and omits its premise, built from the tool's resolved
  program and never from text (`Research/notes/316a-alloy-checking-speed-ledger` § 2).
- `tabled-narrower-result-keys` — a recorded result is keyed by everything in its document, so
  any new definition re-solves every row. A key narrowed to what the command depends on would
  let an added law, test, or scenario re-solve only its own rows. It shortens the edit loop and
  takes nothing off a pass from scratch (`316a` § 4.2).
- `tabled-a-budget-that-no-machine-changes` — a budget counted in solver work and not in seconds
  would let the fourth kind of question be asked on any machine, for the search phase
  (`Research/notes/30Y-assay-design-tier-models-in-alloy` § 3.1).
- `tabled-another-solver-for-exploration` — an external or parallel solver, for the first two
  kinds of question only. It can speed the search phase and never translation, and its results
  cannot enter a record that is keyed to the committed solver (`316a` § 3.1).
- `tabled-narrower-derived-relations` — lower the arity of the widest derived relations, since
  arity is the source of the universe's hard edge. Set aside as invasive
  (`Research/notes/316-identity-sittings-ledger` § 19).
- `tabled-a-time-limit-as-a-build-rule` — a command over a stated limit is restructured before
  the next claim is added. Unruled
  (`Research/notes/313-performance-and-readability-plan-for-the-identity-specification` § 1.3).
- `tabled-separately-checked-parts` — worth another look only for a specification whose parts
  depend on one another in one direction, or meet through a narrow interface. Measure first how
  much of each part the others never see (`313` § 4).
- `tabled-other-hardware` — owned machines, a cluster of them, and a large rented machine were
  weighed and turned down: none divides one command, and the limit that decides whether a check
  can be recorded is defined on the shared runner, so a measurement taken there answers the cost
  question at once and one taken elsewhere must be taken again. One case stands apart: a machine
  with no job time limit and more memory can hold a command that no hosted job can. Raise it
  when a claim is about to be lowered for that reason alone (`316a` § 13).
- `tabled-paid-runners-for-one-use` — considered only for a single use, never by the month, and
  not needed while the free runners hold the work (`316a` § 8).
