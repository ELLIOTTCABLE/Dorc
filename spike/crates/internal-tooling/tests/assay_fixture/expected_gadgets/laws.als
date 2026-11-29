module laws
open species
check everyGizmoSpokenIsHeard { all l: MSite | Gizmo & l.speech in Heard } for 3 but 2 Int
run everyGizmoSpokenIsHeard_premise { some l: MSite | some Gizmo & l.speech } for 3 but 2 Int
check wobblyNeedsAWobble { all l: MSite | wobbly[l] implies some Wobble & l.speech } for 3 but 2 Int
