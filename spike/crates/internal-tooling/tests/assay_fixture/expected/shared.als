module shared
open assay
sig Speaker {}
abstract sig Blurb extends Claim { speaker: one Speaker }
sig Heard in Blurb {}
fact { all b: Blurb | b in Heard iff b in MSite.speech }
fact { all l: MSite | l not in l.^sitesBefore }
