module assay
sig Shword { class: set Class }
sig Class {}
abstract sig Claim {}
sig MSite { sitesBefore: set MSite, speech: set Claim, cmd: one Shword, argv: seq Shword }
