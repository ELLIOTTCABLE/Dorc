module book_loops
open claims
open words_loops
one sig site_1, site_2, site_3 extends MSite {}
fact { site_1.cmd = spin and site_1.argv = 0->sprocket_path and no site_1.sitesBefore }
fact { site_2.cmd = twirl and site_2.argv = 0->release_path and site_2.sitesBefore = site_1 }
fact { site_3.cmd = frob and site_3.argv = 0->w__dash_c + 1->w__sq_x_sp_y_sq_ + 2->w__slash_tmp_slash_gadget and site_3.sitesBefore = site_1 + site_2 }
fact { site_1.speech = alice_kit }
fact { site_2.speech = site_1.speech }
fact { site_3.speech = site_2.speech }
check site_1 { (site_1.cmd = spin) } for 4 but 3 Int, 3 seq, exactly 9 Shword, exactly 1 Class, exactly 3 MSite, exactly 3 Claim
check site_2 { (site_1.cmd = spin) implies (site_2.argv[0] = release_path) } for 4 but 3 Int, 3 seq, exactly 9 Shword, exactly 1 Class, exactly 3 MSite, exactly 3 Claim
check site_3 { ((site_1.cmd = spin) and (site_2.argv[0] = release_path)) implies (some site_3.sitesBefore) } for 4 but 3 Int, 3 seq, exactly 9 Shword, exactly 1 Class, exactly 3 MSite, exactly 3 Claim
check every_site { { (site_1.cmd = spin) } and { (site_1.cmd = spin) implies (site_2.argv[0] = release_path) } and { ((site_1.cmd = spin) and (site_2.argv[0] = release_path)) implies (some site_3.sitesBefore) } } for 4 but 3 Int, 3 seq, exactly 9 Shword, exactly 1 Class, exactly 3 MSite, exactly 3 Claim
run loops { (site_1.cmd = spin) and (site_2.argv[0] = release_path) and (some site_3.sitesBefore) } for 4 but 3 Int, 3 seq, exactly 9 Shword, exactly 1 Class, exactly 3 MSite, exactly 3 Claim
