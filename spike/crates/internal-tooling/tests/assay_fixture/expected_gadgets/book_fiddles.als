module book_fiddles
open claims
open words_fiddles
one sig site_1 extends MSite {}
fact { site_1.cmd = twiddle and site_1.argv = 0->knob_path and no site_1.sitesBefore }
fact { site_1.speech = alice__twiddle_gizmos }
check site_1 { (wobbly[site_1]) } for 4 but 3 Int, 3 seq, exactly 2 Shword, exactly 0 Class, exactly 1 MSite, exactly 1 Claim
run fiddles { (wobbly[site_1]) } for 4 but 3 Int, 3 seq, exactly 2 Shword, exactly 0 Class, exactly 1 MSite, exactly 1 Claim
