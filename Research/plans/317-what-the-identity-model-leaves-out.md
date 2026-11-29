# 317 — What the identity model leaves out

> AI-authored (Fable, 2026-11-29, at the human's direction). Plans-tier and ahistorical: a short
> register of ops mechanisms that `specs/311-identity.assay.md` does not model, kept so that a
> standing exclusion is never read as an answer. It rules nothing and schedules nothing. An entry
> leaves this document when a specification covers its mechanism. Grades: +SURE / ~SUSPECT.

## § 0-what-the-model-does-hold

- Time in the model is logical: the probe, then MExecutions in an order (`311:1.11.3`). It holds
  no clock and no duration.
- A loop is in. A site can execute any number of times, and the model fixes neither the count nor
  which iteration comes when: `for f in *.conf`, an `until` whose bound nobody knows.
- Change that no book action causes is not an exclusion of this kind. It is a ruled horizon
  (`314a:rul-host-state-changes-only-at-book-actions`).

## § 1-loads-chosen-while-the-book-runs

- The mechanism: which statements exist depends on what executed. `. "./$flavour.sh"`; `if [ -f
  local.sh ]; then . ./local.sh; fi`; a load inside a function or a loop; a later load that
  displaces an earlier one's claim.
- The model today: a statement is in force for the whole book when any line carries it
  (`specs/shared.assay.md` § 1). Nothing comes into force at an execution, and nothing is
  displaced.
- What the exclusion costs: a book whose speech differs by branch is written as two books.
- Where the latitude is kept: `30Y` § 4 (speech is per line and is data; conditional loads as two
  speech sets).

## § 2-concurrency-that-the-shell-starts

- The mechanism: two things the book started run at once. `cmd &` with or without `wait`; the
  stages of a pipeline; a child that detaches and outlives its line.
- The model today: MExecutions are totally ordered, no two overlap, and every write belongs to
  the MExecution of the line that started it.
- What the exclusion costs: a write from a background job is modelled as landing before the next
  line, which is one of its possible orders and not the only one.
- The boundary as accepted: `314a` § 1.5 (`concurrency-punt-boundary`). The order of MExecutions is
  written by hand in the fences, and not through a library order, so that it can become partial.
  ~SUSPECT nothing checked under a total order carries over unexamined.

## § 3-effects-that-land-later-and-waiting-for-them

- The mechanism: the other party is outside the shell, and the book can poll it and cannot
  `wait` on it. A command returns before its effect lands: `systemctl restart`, a dpkg trigger, a
  queued job, replication, a rolling deploy that an external tool runs for minutes, a timer that
  the book installs. The admin's half is the wait: `until curl -f "$host/ready"; do sleep 5;
  done`, a bare `sleep`, a `timeout`.
- The model today: every effect of a line is at that line's MExecution, and nothing lands after
  it. A wait loop is an ordinary loop of reads; that it orders a late effect before the next line
  is not said anywhere. A `sleep` is a line that writes nothing.
- What the exclusion costs: a fact measured between a command's return and its effect's landing
  is modelled as measured after the landing.
- Positions that disagree, unreconciled: `312b` § 3 (`time-bridge-in-scope-gently`: one
  declaration that an effect is asynchronous, closed by the tool's wait or the admin's) and `314a`
  § 1.4 to § 1.5 (`sleep` orders nothing; the wait, the join, and synchronous-or-asynchronous
  declarations are all outside).
- The forcing cases: `GOTCHAS:effects-land-after-the-command-returns`,
  `GOTCHAS:a-changed-write-needs-a-reload-nobody-declared`.

## § 4-order-that-only-an-author-could-tighten

- The mechanism: sh's own control flow does not say how often, or in what order, something runs.
  `retry 3 apt-get update` runs its guest one to three times; `xargs -n1 rm <list` runs it once
  for each item; `find . -exec chmod g-w {} +` batches; a `wait` says that a background job has
  finished. Only the author of `retry` or of `xargs` knows which.
- The model today: which command may execute before which is the engine's, read from sh control
  flow, and no statement can change it. It may always be too generous, since one more "may
  execute before" only withdraws more answers. So a guest under any wrapper is read as able to
  run any number of times.
- What the exclusion costs: nothing an oracle or a book says can make Dorc believe that one
  command cannot run before another, or runs exactly once. Every such statement would remove an
  order, which makes it a closure, the kind of statement that is dangerous when false.
- Where it meets the rest: the removals an author would want are the join of § 2 and the
  synchronous effect of § 3. The engine's reading of sh control flow stays the floor under any
  of them.
