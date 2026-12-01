module book_twirls
open claims
open words_twirls
fact { some k: Knob | k.tag = knob_word }
one sig site_2, site_3, site_4 extends MSite {}
one sig bob__this_spin_jiggles extends Jiggle {} { speaker = bob at = site_2 }
fact { site_2.cmd = spin and site_2.argv = 0->sprocket_path + 1->append_spin_log + 2->stderr_to_stdout and no site_2.sitesBefore }
fact { site_3.cmd = twirl and site_3.argv = 0->sprocket_path and site_3.sitesBefore = site_2 }
fact { site_4.cmd = frob and site_4.argv = 0->w__dash_c + 1->w__sq_x_sp_y_sq_ + 2->w__slash_tmp_slash_gadget and site_4.sitesBefore = site_2 + site_3 }
fact { site_2.speech = alice_kit + bob__twirl_wobbles_on_the_sprocket_heap + bob__this_spin_jiggles }
fact { site_3.speech = site_2.speech }
fact { site_4.speech = site_3.speech }
check site_2 { (some j: Jiggle & site_2.speech | j.at = site_2) } for 5 but 3 Int, 3 seq, exactly 13 Shword, exactly 1 Class, exactly 3 MSite, exactly 4 Claim
check site_3 { (some j: Jiggle & site_2.speech | j.at = site_2) implies (site_3.argv[0] in gizmo.~class) } for 4 but 3 Int, 3 seq, exactly 13 Shword, exactly 1 Class, exactly 3 MSite, exactly 4 Claim
check site_4 { ((some j: Jiggle & site_2.speech | j.at = site_2) and (site_3.argv[0] in gizmo.~class)) implies (site_4.argv[2] in gizmo.~class) } for 5 but 3 Int, 3 seq, exactly 13 Shword, exactly 1 Class, exactly 3 MSite, exactly 4 Claim
check every_site { { (some j: Jiggle & site_2.speech | j.at = site_2) } and { ((some j: Jiggle & site_2.speech | j.at = site_2) and (site_3.argv[0] in gizmo.~class)) implies (site_4.argv[2] in gizmo.~class) } } for 5 but 3 Int, 3 seq, exactly 13 Shword, exactly 1 Class, exactly 3 MSite, exactly 4 Claim
run twirls { (some j: Jiggle & site_2.speech | j.at = site_2) and (site_3.argv[0] in gizmo.~class) and (site_4.argv[2] in gizmo.~class) } for 5 but 3 Int, 3 seq, exactly 13 Shword, exactly 1 Class, exactly 3 MSite, exactly 4 Claim
