---- MODULE StarterModules ----
EXTENDS Naturals
VARIABLES
    selected,
    presentFiles,
    owner,
    hashOK,
    wiredItems,
    migTomb,
    phase,
    applyStage,
    opKind,
    opModule,
    opForce,
    touchedFiles,
    targetSelected,
    targetMigTomb,
    snapSelected,
    snapPresentFiles,
    snapOwner,
    snapHashOK,
    snapWiredItems,
    snapMigTomb,
    probePhase,
    baseSelected,
    baseMigTomb
Modules == {"A", "B", "C"}
AllFiles == {"fCore", "fUser", "fA", "fB", "fC"}
FileModule == [f \in AllFiles |-> IF f = "fA" THEN "A" ELSE IF f = "fB" THEN "B" ELSE IF f = "fC" THEN "C" ELSE "none"]
ModFiles == [m \in Modules |-> IF m = "A" THEN {"fA"} ELSE IF m = "B" THEN {"fB"} ELSE {"fC"}]
ReqOf == [m \in Modules |-> IF m = "B" THEN {"A"} ELSE {}]
ClosureOf == [m \in Modules |-> IF m = "A" THEN {"A"} ELSE IF m = "B" THEN {"A", "B"} ELSE {"C"}]
ConflictWith == [m \in Modules |-> IF m = "B" THEN {"C"} ELSE IF m = "C" THEN {"B"} ELSE {}]
DepOf == [m \in Modules |-> IF m = "A" THEN {"depA"} ELSE IF m = "B" THEN {"depB"} ELSE {"depC"}]
LocOf == [m \in Modules |-> IF m = "A" THEN {"locA"} ELSE IF m = "B" THEN {"locB"} ELSE {"locC"}]
HostOf == [m \in Modules |-> IF m = "A" THEN {"hostA"} ELSE IF m = "B" THEN {"hostB"} ELSE {"hostC"}]
CmdOf == [m \in Modules |-> IF m = "A" THEN {"cmdA"} ELSE IF m = "B" THEN {"cmdB"} ELSE {"cmdC"}]
AssetOf == [m \in Modules |-> IF m = "A" THEN {"assetA"} ELSE IF m = "B" THEN {"assetB"} ELSE {"assetC"}]
PageOf == [m \in Modules |-> IF m = "A" THEN {"pageA"} ELSE IF m = "B" THEN {"pageB"} ELSE {"pageC"}]
SrvOf == [m \in Modules |-> IF m = "B" THEN {"srvB"} ELSE {}]
MigOf == [m \in Modules |-> IF m = "A" THEN {"migA"} ELSE IF m = "B" THEN {"migB"} ELSE {"migC"}]
CatDeps == {"depCore", "depA", "depB", "depC"}
CatLocales == {"locCore", "locA", "locB", "locC"}
CatHosts == {"hostCore", "hostA", "hostB", "hostC"}
CatCmds == {"cmdCore", "cmdA", "cmdB", "cmdC"}
CatAssets == {"assetCore", "assetA", "assetB", "assetC"}
CatPages == {"pageA", "pageB", "pageC"}
CatServers == {"srvB"}
CatMigs == {"migCore", "migA", "migB", "migC"}
AllWiredItems == CatDeps \union CatLocales \union CatHosts \union CatCmds \union CatAssets \union CatPages \union CatServers \union CatMigs
DerFiles(S) == {"fCore", "fUser"} \union UNION {ModFiles[m] : m \in S}
DerOwnerFn(S) == [f \in AllFiles |-> IF f = "fCore" THEN "core" ELSE IF f = "fUser" THEN "user" ELSE IF FileModule[f] \in S THEN FileModule[f] ELSE "none"]
DerDeps(S) == {"depCore"} \union UNION {DepOf[m] : m \in S}
DerLocales(S) == {"locCore"} \union UNION {LocOf[m] : m \in S}
DerHosts(S) == {"hostCore"} \union UNION {HostOf[m] : m \in S}
DerCmds(S) == {"cmdCore"} \union UNION {CmdOf[m] : m \in S}
DerAssets(S) == {"assetCore"} \union UNION {AssetOf[m] : m \in S}
DerPages(S) == UNION {PageOf[m] : m \in S}
DerServers(S) == UNION {SrvOf[m] : m \in S}
DerMigActive(S) == {"migCore"} \union UNION {MigOf[m] : m \in S}
DerWiredItems(S) == DerDeps(S) \union DerLocales(S) \union DerHosts(S) \union DerCmds(S) \union DerAssets(S) \union DerPages(S) \union DerServers(S) \union DerMigActive(S)
TargetWiredItems == DerWiredItems(targetSelected) \union targetMigTomb
WellSelected(S) == (\A m \in S : ClosureOf[m] \subseteq S) /\ (\A m \in S : ConflictWith[m] \cap S = {})
EditedFiles == {f \in presentFiles : owner[f] \in Modules \union {"core"} /\ f \notin hashOK}
SnapEditedFiles == {f \in snapPresentFiles : snapOwner[f] \in Modules \cup {"core"} /\ f \notin snapHashOK}
DiskMatchesTarget == presentFiles = DerFiles(targetSelected) /\ owner = DerOwnerFn(targetSelected) /\ wiredItems = TargetWiredItems /\ ((touchedFiles \cap DerFiles(targetSelected)) \subseteq hashOK)
StageOfItem(i) == IF i \in CatDeps THEN 1 ELSE IF i \in CatLocales THEN 2 ELSE IF i \in CatHosts THEN 3 ELSE IF i \in CatCmds THEN 4 ELSE IF i \in CatAssets THEN 5 ELSE IF i \in CatPages THEN 6 ELSE IF i \in CatServers THEN 7 ELSE IF i \in CatMigs THEN 8 ELSE 0
CatAtStage(k) == IF k = 1 THEN CatDeps ELSE IF k = 2 THEN CatLocales ELSE IF k = 3 THEN CatHosts ELSE IF k = 4 THEN CatCmds ELSE IF k = 5 THEN CatAssets ELSE IF k = 6 THEN CatPages ELSE IF k = 7 THEN CatServers ELSE IF k = 8 THEN CatMigs ELSE {}
StageMatches(k) == IF k = 0 THEN (presentFiles = DerFiles(targetSelected) /\ owner = DerOwnerFn(targetSelected) /\ ((touchedFiles \cap DerFiles(targetSelected)) \subseteq hashOK)) ELSE (wiredItems \cap CatAtStage(k) = TargetWiredItems \cap CatAtStage(k))
CommittedMatchesSnap == selected = snapSelected /\ presentFiles = snapPresentFiles /\ owner = snapOwner /\ hashOK = snapHashOK /\ wiredItems = snapWiredItems /\ migTomb = snapMigTomb
Init ==
    /\ selected = {}
    /\ presentFiles = {"fCore", "fUser"}
    /\ owner = DerOwnerFn({})
    /\ hashOK = {"fCore"}
    /\ wiredItems = DerWiredItems({})
    /\ migTomb = {}
    /\ phase = "idle"
    /\ applyStage = 0
    /\ opKind = "none"
    /\ opModule = "none"
    /\ opForce = FALSE
    /\ touchedFiles = {}
    /\ targetSelected = {}
    /\ targetMigTomb = {}
    /\ snapSelected = {}
    /\ snapPresentFiles = {"fCore", "fUser"}
    /\ snapOwner = DerOwnerFn({})
    /\ snapHashOK = {"fCore"}
    /\ snapWiredItems = DerWiredItems({})
    /\ snapMigTomb = {}
    /\ probePhase = 0
    /\ baseSelected = {}
    /\ baseMigTomb = {}
Vars == <<selected, presentFiles, owner, hashOK, wiredItems, migTomb, phase, applyStage, opKind, opModule, opForce, touchedFiles, targetSelected, targetMigTomb, snapSelected, snapPresentFiles, snapOwner, snapHashOK, snapWiredItems, snapMigTomb, probePhase, baseSelected, baseMigTomb>>
BeginAdd(m, force) ==
    /\ phase = "idle"
    /\ m \in Modules
    /\ m \notin selected
    /\ WellSelected(selected \union ClosureOf[m])
    /\ (force \/ (({"fCore"} \union UNION {ModFiles[x] : x \in ClosureOf[m] \ selected}) \cap EditedFiles) = {})
    /\ snapSelected' = selected
    /\ snapPresentFiles' = presentFiles
    /\ snapOwner' = owner
    /\ snapHashOK' = hashOK
    /\ snapWiredItems' = wiredItems
    /\ snapMigTomb' = migTomb
    /\ targetSelected' = selected \union ClosureOf[m]
    /\ targetMigTomb' = migTomb \ DerMigActive(selected \union ClosureOf[m])
    /\ touchedFiles' = {"fCore"} \union UNION {ModFiles[x] : x \in ClosureOf[m] \ selected}
    /\ phase' = "applying"
    /\ applyStage' = 0
    /\ opKind' = "add"
    /\ opModule' = m
    /\ opForce' = force
    /\ probePhase' = 0
    /\ baseSelected' = selected
    /\ baseMigTomb' = migTomb
    /\ UNCHANGED <<selected, presentFiles, owner, hashOK, wiredItems, migTomb>>
BeginRemove(m, force) ==
    /\ phase = "idle"
    /\ m \in selected
    /\ {x \in selected : x # m /\ m \in ClosureOf[x]} = {}
    /\ WellSelected(selected \ {m})
    /\ (force \/ (({"fCore"} \union ModFiles[m]) \cap EditedFiles) = {})
    /\ snapSelected' = selected
    /\ snapPresentFiles' = presentFiles
    /\ snapOwner' = owner
    /\ snapHashOK' = hashOK
    /\ snapWiredItems' = wiredItems
    /\ snapMigTomb' = migTomb
    /\ targetSelected' = selected \ {m}
    /\ targetMigTomb' = migTomb \union MigOf[m]
    /\ touchedFiles' = {"fCore"} \union ModFiles[m]
    /\ phase' = "applying"
    /\ applyStage' = 0
    /\ opKind' = "remove"
    /\ opModule' = m
    /\ opForce' = force
    /\ probePhase' = IF probePhase = 1 /\ m = "A" THEN 1 ELSE 0
    /\ baseSelected' = IF probePhase = 1 /\ m = "A" THEN baseSelected ELSE selected
    /\ baseMigTomb' = IF probePhase = 1 /\ m = "A" THEN baseMigTomb ELSE migTomb
    /\ UNCHANGED <<selected, presentFiles, owner, hashOK, wiredItems, migTomb>>
BeginRemoveWithDependents(m, force) ==
    /\ phase = "idle"
    /\ m \in selected
    /\ WellSelected(selected \ {x \in selected : x = m \/ m \in ClosureOf[x]})
    /\ (force \/ (({"fCore"} \union UNION {ModFiles[x] : x \in {y \in selected : y = m \/ m \in ClosureOf[y]}}) \cap EditedFiles) = {})
    /\ snapSelected' = selected
    /\ snapPresentFiles' = presentFiles
    /\ snapOwner' = owner
    /\ snapHashOK' = hashOK
    /\ snapWiredItems' = wiredItems
    /\ snapMigTomb' = migTomb
    /\ targetSelected' = selected \ {x \in selected : x = m \/ m \in ClosureOf[x]}
    /\ targetMigTomb' = migTomb \union UNION {MigOf[x] : x \in {y \in selected : y = m \/ m \in ClosureOf[y]}}
    /\ touchedFiles' = {"fCore"} \union UNION {ModFiles[x] : x \in {y \in selected : y = m \/ m \in ClosureOf[y]}}
    /\ phase' = "applying"
    /\ applyStage' = 0
    /\ opKind' = "remove"
    /\ opModule' = m
    /\ opForce' = force
    /\ probePhase' = IF probePhase = 1 /\ m = "A" THEN 1 ELSE 0
    /\ baseSelected' = IF probePhase = 1 /\ m = "A" THEN baseSelected ELSE selected
    /\ baseMigTomb' = IF probePhase = 1 /\ m = "A" THEN baseMigTomb ELSE migTomb
    /\ UNCHANGED <<selected, presentFiles, owner, hashOK, wiredItems, migTomb>>
BeginRegen(force) ==
    /\ phase = "idle"
    /\ (force \/ ((DerFiles(selected) \ {"fUser"}) \cap EditedFiles) = {})
    /\ snapSelected' = selected
    /\ snapPresentFiles' = presentFiles
    /\ snapOwner' = owner
    /\ snapHashOK' = hashOK
    /\ snapWiredItems' = wiredItems
    /\ snapMigTomb' = migTomb
    /\ targetSelected' = selected
    /\ targetMigTomb' = migTomb
    /\ touchedFiles' = DerFiles(selected) \ {"fUser"}
    /\ phase' = "applying"
    /\ applyStage' = 0
    /\ opKind' = "regen"
    /\ opModule' = "none"
    /\ opForce' = force
    /\ probePhase' = 0
    /\ baseSelected' = selected
    /\ baseMigTomb' = migTomb
    /\ UNCHANGED <<selected, presentFiles, owner, hashOK, wiredItems, migTomb>>
FixFile ==
    \E f \in AllFiles :
        /\ phase = "applying"
        /\ applyStage = 0
        /\ ((f \in presentFiles /\ owner[f] # DerOwnerFn(targetSelected)[f]) \/ (f \in presentFiles /\ f \notin DerFiles(targetSelected)) \/ (f \notin presentFiles /\ f \in DerFiles(targetSelected)))
        /\ presentFiles' = IF f \in DerFiles(targetSelected) THEN presentFiles \union {f} ELSE presentFiles \ {f}
        /\ owner' = [x \in AllFiles |-> IF x = f THEN DerOwnerFn(targetSelected)[f] ELSE owner[x]]
        /\ hashOK' = IF f \in DerFiles(targetSelected) THEN hashOK \union {f} ELSE hashOK \ {f}
        /\ UNCHANGED <<selected, wiredItems, migTomb, phase, applyStage, opKind, opModule, opForce, touchedFiles, targetSelected, targetMigTomb, snapSelected, snapPresentFiles, snapOwner, snapHashOK, snapWiredItems, snapMigTomb, probePhase, baseSelected, baseMigTomb>>
RewriteTouchedFile ==
    \E f \in AllFiles :
        /\ phase = "applying"
        /\ applyStage = 0
        /\ f \in touchedFiles
        /\ f \in presentFiles
        /\ f \notin hashOK
        /\ f \in DerFiles(targetSelected)
        /\ owner[f] = DerOwnerFn(targetSelected)[f]
        /\ hashOK' = hashOK \union {f}
        /\ UNCHANGED <<selected, presentFiles, owner, wiredItems, migTomb, phase, applyStage, opKind, opModule, opForce, touchedFiles, targetSelected, targetMigTomb, snapSelected, snapPresentFiles, snapOwner, snapHashOK, snapWiredItems, snapMigTomb, probePhase, baseSelected, baseMigTomb>>
FixWiredItem ==
    \E i \in AllWiredItems :
        /\ phase = "applying"
        /\ applyStage >= 1
        /\ applyStage <= 8
        /\ applyStage = StageOfItem(i)
        /\ ((i \in wiredItems /\ i \notin TargetWiredItems) \/ (i \notin wiredItems /\ i \in TargetWiredItems))
        /\ wiredItems' = IF i \in TargetWiredItems THEN wiredItems \union {i} ELSE wiredItems \ {i}
        /\ UNCHANGED <<selected, presentFiles, owner, hashOK, migTomb, phase, applyStage, opKind, opModule, opForce, touchedFiles, targetSelected, targetMigTomb, snapSelected, snapPresentFiles, snapOwner, snapHashOK, snapWiredItems, snapMigTomb, probePhase, baseSelected, baseMigTomb>>
AdvanceStage ==
    /\ phase = "applying"
    /\ applyStage < 9
    /\ StageMatches(applyStage)
    /\ applyStage' = applyStage + 1
    /\ UNCHANGED <<selected, presentFiles, owner, hashOK, wiredItems, migTomb, phase, opKind, opModule, opForce, touchedFiles, targetSelected, targetMigTomb, snapSelected, snapPresentFiles, snapOwner, snapHashOK, snapWiredItems, snapMigTomb, probePhase, baseSelected, baseMigTomb>>
Commit ==
    /\ phase = "applying"
    /\ applyStage = 9
    /\ DiskMatchesTarget
    /\ selected' = targetSelected
    /\ migTomb' = targetMigTomb
    /\ phase' = "idle"
    /\ applyStage' = 0
    /\ opKind' = "none"
    /\ opModule' = "none"
    /\ opForce' = FALSE
    /\ touchedFiles' = {}
    /\ probePhase' = IF probePhase = 0 /\ opKind = "add" /\ opModule = "A" THEN 1 ELSE IF probePhase = 1 /\ opKind = "remove" /\ opModule = "A" THEN 2 ELSE probePhase
    /\ UNCHANGED <<presentFiles, owner, hashOK, wiredItems, targetSelected, targetMigTomb, snapSelected, snapPresentFiles, snapOwner, snapHashOK, snapWiredItems, snapMigTomb, baseSelected, baseMigTomb>>
Fail ==
    /\ phase = "applying"
    /\ phase' = "recovering"
    /\ UNCHANGED <<selected, presentFiles, owner, hashOK, wiredItems, migTomb, applyStage, opKind, opModule, opForce, touchedFiles, targetSelected, targetMigTomb, snapSelected, snapPresentFiles, snapOwner, snapHashOK, snapWiredItems, snapMigTomb, probePhase, baseSelected, baseMigTomb>>
Recover ==
    /\ phase = "recovering"
    /\ selected' = snapSelected
    /\ presentFiles' = snapPresentFiles
    /\ owner' = snapOwner
    /\ hashOK' = snapHashOK
    /\ wiredItems' = snapWiredItems
    /\ migTomb' = snapMigTomb
    /\ phase' = "idle"
    /\ applyStage' = 0
    /\ opKind' = "none"
    /\ opModule' = "none"
    /\ opForce' = FALSE
    /\ touchedFiles' = {}
    /\ targetSelected' = snapSelected
    /\ targetMigTomb' = snapMigTomb
    /\ UNCHANGED <<snapSelected, snapPresentFiles, snapOwner, snapHashOK, snapWiredItems, snapMigTomb, probePhase, baseSelected, baseMigTomb>>
UserEdit ==
    \E f \in AllFiles :
        /\ phase = "idle"
        /\ f \in hashOK
        /\ owner[f] \in Modules \union {"core"}
        /\ hashOK' = hashOK \ {f}
        /\ UNCHANGED <<selected, presentFiles, owner, wiredItems, migTomb, phase, applyStage, opKind, opModule, opForce, touchedFiles, targetSelected, targetMigTomb, snapSelected, snapPresentFiles, snapOwner, snapHashOK, snapWiredItems, snapMigTomb, probePhase, baseSelected, baseMigTomb>>
Next ==
    \/ (\E m \in Modules : BeginAdd(m, FALSE) \/ BeginAdd(m, TRUE) \/ BeginRemove(m, FALSE) \/ BeginRemove(m, TRUE) \/ BeginRemoveWithDependents(m, FALSE) \/ BeginRemoveWithDependents(m, TRUE))
    \/ BeginRegen(FALSE)
    \/ BeginRegen(TRUE)
    \/ FixFile
    \/ RewriteTouchedFile
    \/ FixWiredItem
    \/ AdvanceStage
    \/ Commit
    \/ Fail
    \/ Recover
    \/ UserEdit
Spec == Init /\ [][Next]_Vars /\ WF_Vars(Next) /\ WF_Vars(Recover)
TypeOK ==
    /\ selected \in SUBSET Modules
    /\ presentFiles \in SUBSET AllFiles
    /\ owner \in [AllFiles -> (Modules \union {"core", "user", "none"})]
    /\ hashOK \in SUBSET AllFiles
    /\ wiredItems \in SUBSET AllWiredItems
    /\ migTomb \in SUBSET (CatMigs \ {"migCore"})
    /\ phase \in {"idle", "applying", "recovering"}
    /\ applyStage \in 0..9
    /\ opKind \in {"none", "add", "remove", "regen"}
    /\ opModule \in Modules \union {"none"}
    /\ opForce \in BOOLEAN
    /\ touchedFiles \in SUBSET AllFiles
    /\ targetSelected \in SUBSET Modules
    /\ targetMigTomb \in SUBSET (CatMigs \ {"migCore"})
    /\ snapSelected \in SUBSET Modules
    /\ snapPresentFiles \in SUBSET AllFiles
    /\ snapOwner \in [AllFiles -> (Modules \union {"core", "user", "none"})]
    /\ snapHashOK \in SUBSET AllFiles
    /\ snapWiredItems \in SUBSET AllWiredItems
    /\ snapMigTomb \in SUBSET (CatMigs \ {"migCore"})
    /\ probePhase \in {0, 1, 2}
    /\ baseSelected \in SUBSET Modules
    /\ baseMigTomb \in SUBSET (CatMigs \ {"migCore"})
RequiresClosureSelected == \A m \in selected : ClosureOf[m] \subseteq selected
ConflictFree == \A m \in selected : ConflictWith[m] \cap selected = {}
CoreUserAlways == "fCore" \in presentFiles /\ "fUser" \in presentFiles /\ owner["fCore"] = "core" /\ owner["fUser"] = "user"
HashSound == hashOK \subseteq {f \in presentFiles : owner[f] \in Modules \union {"core"}}
SnapshotSelectedHeld == ((phase = "applying" \/ phase = "recovering") => (selected = snapSelected /\ migTomb = snapMigTomb))
SnapshotWellSelected == WellSelected(snapSelected)
NoUnforcedTouchOfEdited == ((phase # "idle" /\ ~opForce) => (touchedFiles \cap SnapEditedFiles = {}))
ApplyWithinScope == (phase # "idle" => (presentFiles \subseteq snapPresentFiles \union DerFiles(targetSelected) /\ wiredItems \subseteq snapWiredItems \union TargetWiredItems))
IdleFiles == (phase = "idle" => (presentFiles = DerFiles(selected)))
IdleOwner == (phase = "idle" => (owner = DerOwnerFn(selected)))
IdleDeps == (phase = "idle" => ((wiredItems \cap CatDeps) = DerDeps(selected)))
IdleLocales == (phase = "idle" => ((wiredItems \cap CatLocales) = DerLocales(selected)))
IdleHosts == (phase = "idle" => ((wiredItems \cap CatHosts) = DerHosts(selected)))
IdleCommands == (phase = "idle" => ((wiredItems \cap CatCmds) = DerCmds(selected)))
IdleAssets == (phase = "idle" => ((wiredItems \cap CatAssets) = DerAssets(selected)))
IdlePages == (phase = "idle" => ((wiredItems \cap CatPages) = DerPages(selected)))
IdleServers == (phase = "idle" => ((wiredItems \cap CatServers) = DerServers(selected)))
IdleMigrations == (phase = "idle" => ((wiredItems \cap CatMigs) = (DerMigActive(selected) \union migTomb)))
TombstoneDisjoint == migTomb \cap DerMigActive(selected) = {}
TombstoneSubsetModules == migTomb \subseteq UNION {MigOf[m] : m \in Modules}
RoundTripA == ((probePhase = 2 /\ phase = "idle") => (selected = baseSelected /\ migTomb = ((baseMigTomb \union MigOf["A"]) \ DerMigActive(baseSelected))))
RollbackAfterFail == [](phase = "recovering" => <>(phase = "idle" /\ CommittedMatchesSnap))
EventuallyIdleAfterApplying == [](phase = "applying" => <>(phase = "idle"))
====
