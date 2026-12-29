---- MODULE StarterModules ----
CONSTANT Platform
VARIABLES
    phase,
    requested,
    selected,
    edited,
    tombstones,
    touched,
    diskSelected,
    diskTombstones,
    snapEdited,
    targetRequested,
    targetSelected,
    targetTombstones,
    opKind,
    opForce,
    opModule

Modules == {"A", "B", "C", "D"}
CoreModules == {"D"}
NativeOnlyModules == {"C"}
ClosureOf == [m \in Modules |->
    IF m = "A" THEN {"A"}
    ELSE IF m = "B" THEN {"A", "B"}
    ELSE IF m = "D" THEN {"D"}
    ELSE {"C"}]
ConflictWith == [m \in Modules |->
    IF m = "B" THEN {"C"}
    ELSE IF m = "C" THEN {"B"}
    ELSE {}]

PlatformAllows(m) == ~(Platform = "wasm" /\ m \in NativeOnlyModules)
PlatformOK(S) == \A m \in S : PlatformAllows(m)
ResolveClosure(S) == CoreModules \union UNION {ClosureOf[m] : m \in S}
WellSelected(S) ==
    /\ \A m \in S : ClosureOf[m] \subseteq S
    /\ \A m \in S : ConflictWith[m] \cap S = {}

Vars == <<phase, requested, selected, edited, tombstones, touched, diskSelected, diskTombstones, snapEdited, targetRequested, targetSelected, targetTombstones, opKind, opForce, opModule>>

Init ==
    /\ phase = "idle"
    /\ requested = {"D"}
    /\ selected = {"D"}
    /\ edited = {}
    /\ tombstones = {}
    /\ touched = {}
    /\ diskSelected = {"D"}
    /\ diskTombstones = {}
    /\ snapEdited = {}
    /\ targetRequested = {"D"}
    /\ targetSelected = {"D"}
    /\ targetTombstones = {}
    /\ opKind = "none"
    /\ opForce = FALSE
    /\ opModule = "none"

BeginAdd(m, force) ==
    LET nextReq == requested \union {m}
        nextSel == ResolveClosure(nextReq)
        scope == selected \union nextSel
    IN
    /\ phase = "idle"
    /\ m \in Modules
    /\ m \notin requested
    /\ WellSelected(nextSel)
    /\ PlatformOK(nextSel)
    /\ (force \/ (scope \cap edited = {}))
    /\ snapEdited' = edited
    /\ targetRequested' = nextReq
    /\ targetSelected' = nextSel
    /\ targetTombstones' = tombstones \ nextSel
    /\ touched' = scope
    /\ phase' = "applying"
    /\ opKind' = "add"
    /\ opForce' = force
    /\ opModule' = m
    /\ UNCHANGED <<requested, selected, edited, tombstones, diskSelected, diskTombstones>>

BeginRemove(m, force) ==
    LET nextReq == requested \ {m}
        nextSel == ResolveClosure(nextReq)
        scope == selected \union nextSel
    IN
    /\ phase = "idle"
    /\ m \in selected
    /\ m \notin CoreModules
    /\ {x \in requested : x # m /\ m \in ClosureOf[x]} = {}
    /\ WellSelected(nextSel)
    /\ (force \/ (scope \cap edited = {}))
    /\ snapEdited' = edited
    /\ targetRequested' = nextReq
    /\ targetSelected' = nextSel
    /\ targetTombstones' = tombstones \union (selected \ nextSel)
    /\ touched' = scope
    /\ phase' = "applying"
    /\ opKind' = "remove"
    /\ opForce' = force
    /\ opModule' = m
    /\ UNCHANGED <<requested, selected, edited, tombstones, diskSelected, diskTombstones>>

BeginRemoveWithDependents(m, force) ==
    LET nextReq == requested \ {x \in requested : x = m \/ m \in ClosureOf[x]}
        nextSel == ResolveClosure(nextReq)
        scope == selected \union nextSel
    IN
    /\ phase = "idle"
    /\ m \in selected
    /\ m \notin CoreModules
    /\ WellSelected(nextSel)
    /\ (force \/ (scope \cap edited = {}))
    /\ snapEdited' = edited
    /\ targetRequested' = nextReq
    /\ targetSelected' = nextSel
    /\ targetTombstones' = tombstones \union (selected \ nextSel)
    /\ touched' = scope
    /\ phase' = "applying"
    /\ opKind' = "remove"
    /\ opForce' = force
    /\ opModule' = m
    /\ UNCHANGED <<requested, selected, edited, tombstones, diskSelected, diskTombstones>>

BeginRegen(force) ==
    /\ phase = "idle"
    /\ (force \/ (selected \cap edited = {}))
    /\ snapEdited' = edited
    /\ targetRequested' = requested
    /\ targetSelected' = selected
    /\ targetTombstones' = tombstones
    /\ touched' = selected
    /\ phase' = "applying"
    /\ opKind' = "regen"
    /\ opForce' = force
    /\ opModule' = "none"
    /\ UNCHANGED <<requested, selected, edited, tombstones, diskSelected, diskTombstones>>

WriteStep ==
    /\ phase = "applying"
    /\ \/ \E m \in targetSelected \ diskSelected :
            /\ diskSelected' = diskSelected \union {m}
            /\ diskTombstones' = diskTombstones \ {m}
            /\ UNCHANGED <<edited>>
       \/ \E m \in diskSelected \ targetSelected :
            /\ diskSelected' = diskSelected \ {m}
            /\ UNCHANGED <<diskTombstones, edited>>
       \/ \E m \in (targetTombstones \ diskTombstones) \ diskSelected :
            /\ diskTombstones' = diskTombstones \union {m}
            /\ UNCHANGED <<diskSelected, edited>>
       \/ /\ opForce
          /\ \E m \in touched \cap edited :
                /\ edited' = edited \ {m}
                /\ UNCHANGED <<diskSelected, diskTombstones>>
    /\ UNCHANGED <<phase, requested, selected, tombstones, touched, snapEdited, targetRequested, targetSelected, targetTombstones, opKind, opForce, opModule>>

Commit ==
    /\ phase = "applying"
    /\ diskSelected = targetSelected
    /\ diskTombstones = targetTombstones
    /\ touched \cap edited = {}
    /\ requested' = targetRequested
    /\ selected' = targetSelected
    /\ tombstones' = targetTombstones
    /\ snapEdited' = edited
    /\ touched' = {}
    /\ phase' = "idle"
    /\ opKind' = "none"
    /\ opForce' = FALSE
    /\ opModule' = "none"
    /\ UNCHANGED <<edited, diskSelected, diskTombstones, targetRequested, targetSelected, targetTombstones>>

Fail ==
    /\ phase = "applying"
    /\ phase' = "recovering"
    /\ UNCHANGED <<requested, selected, edited, tombstones, touched, diskSelected, diskTombstones, snapEdited, targetRequested, targetSelected, targetTombstones, opKind, opForce, opModule>>

Recover ==
    /\ phase = "recovering"
    /\ diskSelected' = selected
    /\ diskTombstones' = tombstones
    /\ edited' = snapEdited
    /\ targetRequested' = requested
    /\ targetSelected' = selected
    /\ targetTombstones' = tombstones
    /\ touched' = {}
    /\ phase' = "idle"
    /\ opKind' = "none"
    /\ opForce' = FALSE
    /\ opModule' = "none"
    /\ UNCHANGED <<requested, selected, tombstones, snapEdited>>

UserEdit ==
    \E m \in selected :
        /\ phase = "idle"
        /\ m \notin edited
        /\ edited' = edited \union {m}
        /\ snapEdited' = edited \union {m}
        /\ UNCHANGED <<phase, requested, selected, tombstones, touched, diskSelected, diskTombstones, targetRequested, targetSelected, targetTombstones, opKind, opForce, opModule>>

Next ==
    \/ (\E m \in Modules :
        \/ BeginAdd(m, FALSE)
        \/ BeginAdd(m, TRUE)
        \/ BeginRemove(m, FALSE)
        \/ BeginRemove(m, TRUE)
        \/ BeginRemoveWithDependents(m, FALSE)
        \/ BeginRemoveWithDependents(m, TRUE))
    \/ BeginRegen(FALSE)
    \/ BeginRegen(TRUE)
    \/ WriteStep
    \/ Commit
    \/ Fail
    \/ Recover
    \/ UserEdit

Spec == Init /\ [][Next]_Vars /\ WF_Vars(Next)

TypeOK ==
    /\ phase \in {"idle", "applying", "recovering"}
    /\ requested \in SUBSET Modules
    /\ selected \in SUBSET Modules
    /\ edited \in SUBSET Modules
    /\ tombstones \in SUBSET (Modules \ CoreModules)
    /\ touched \in SUBSET Modules
    /\ diskSelected \in SUBSET Modules
    /\ diskTombstones \in SUBSET (Modules \ CoreModules)
    /\ snapEdited \in SUBSET Modules
    /\ targetRequested \in SUBSET Modules
    /\ targetSelected \in SUBSET Modules
    /\ targetTombstones \in SUBSET (Modules \ CoreModules)
    /\ opKind \in {"none", "add", "remove", "regen"}
    /\ opForce \in BOOLEAN
    /\ opModule \in Modules \union {"none"}

SelectedIsClosure == selected = ResolveClosure(requested)
ConflictFree == \A m \in selected : ConflictWith[m] \cap selected = {}
CoreAlwaysSelected == CoreModules \subseteq selected /\ CoreModules \subseteq requested
PlatformSafe ==
    /\ PlatformOK(selected)
    /\ (phase # "idle" => PlatformOK(targetSelected))
TombstoneDisjoint == tombstones \cap selected = {}
DiskMatchesCommittedWhenIdle ==
    phase = "idle" => (diskSelected = selected /\ diskTombstones = tombstones /\ snapEdited = edited)
NoUnforcedTouchOfEdited ==
    (phase # "idle" /\ ~opForce) => (touched \cap snapEdited = {} /\ edited = snapEdited)
ApplyWithinScope == phase # "idle" => (
    /\ diskSelected \subseteq selected \union targetSelected
    /\ diskTombstones \subseteq tombstones \union targetTombstones
    /\ touched \subseteq selected \union targetSelected)
TargetWellSelected == WellSelected(targetSelected) /\ targetSelected = ResolveClosure(targetRequested)
RemoveNotCore == (phase # "idle" /\ opKind = "remove") => opModule \notin CoreModules
RemoveTombstones == (phase # "idle" /\ opKind = "remove") => (selected \ targetSelected) \subseteq targetTombstones

RollbackAfterFail == [](phase = "recovering" => <>(phase = "idle" /\ DiskMatchesCommittedWhenIdle))
RecoverRestoresCommitted ==
    [][(phase = "recovering" /\ phase' = "idle") =>
        /\ requested' = requested
        /\ selected' = selected
        /\ tombstones' = tombstones
        /\ diskSelected' = selected
        /\ diskTombstones' = tombstones
        /\ edited' = snapEdited]_Vars
EventuallyIdleAfterApplying == [](phase = "applying" => <>(phase = "idle"))
====
