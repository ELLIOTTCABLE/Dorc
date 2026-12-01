module book_corpus
open claims
open words_corpus
one sig site_1 extends MSite {}
fact { site_1.cmd = assay_colon and no site_1.argv and no site_1.sitesBefore }
fact { site_1.speech = alice__frob_wobbles + bob__spin_wobbles + bob__twirl_wobbles_on_the_sprocket_heap }
check everySpokenWobbleIsHeard { Wobble & MSite.speech in Heard } for 4 but 3 Int, 3 seq, exactly 15 Shword, exactly 1 Class, exactly 1 MSite, exactly 3 Claim
check everyHeardBlurbIsSpoken { Heard in MSite.speech } for 4 but 3 Int, 3 seq, exactly 15 Shword, exactly 1 Class, exactly 1 MSite, exactly 3 Claim
check every_site { { Wobble & MSite.speech in Heard } and { Heard in MSite.speech } } for 4 but 3 Int, 3 seq, exactly 15 Shword, exactly 1 Class, exactly 1 MSite, exactly 3 Claim
run book_corpus {} for 4 but 3 Int, 3 seq, exactly 15 Shword, exactly 1 Class, exactly 1 MSite, exactly 3 Claim
