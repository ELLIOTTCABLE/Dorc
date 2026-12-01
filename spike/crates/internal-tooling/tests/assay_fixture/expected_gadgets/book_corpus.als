module book_corpus
open claims
open words_corpus
one sig site_1 extends MSite {}
fact { site_1.cmd = assay_colon and no site_1.argv and no site_1.sitesBefore }
fact { site_1.speech = alice__twiddle_gizmos }
check theTwiddleGizmoIsHeard { alice__twiddle_gizmos in Heard } for 4 but 3 Int, 3 seq, exactly 3 Shword, exactly 0 Class, exactly 1 MSite, exactly 1 Claim
run book_corpus {} for 4 but 3 Int, 3 seq, exactly 3 Shword, exactly 0 Class, exactly 1 MSite, exactly 1 Claim
