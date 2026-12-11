---- MODULE StarterModules ----
EXTENDS Naturals
CONSTANT Platform
VARIABLES
    selected,
    requested,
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
    targetRequested,
    targetMigTomb,
    snapSelected,
    snapRequested,
    snapPresentFiles,
    snapOwner,
    snapHashOK,
    snapWiredItems,
    snapMigTomb,
    probePhase,
    baseSelected,
    baseMigTomb,
    probeBPhase,
    baseRequested,
    baseMigTombB,
    modState,
    snapModState,
    npPhase,
    npBaseSelected,
    npBaseRequested,
    npBasePresentFiles,
    npBaseMigTomb,
    npBaseModState
Modules == {"A", "B", "C", "D"}
AllFiles == {"fCore", "fUser", "fA", "fB", "fC", "fD"}
FileModule == [f \in AllFiles |-> IF f = "fA" THEN "A" ELSE IF f = "fB" THEN "B" ELSE IF f = "fC" THEN "C" ELSE IF f = "fD" THEN "D" ELSE "none"]
ModFiles == [m \in Modules |-> IF m = "A" THEN {"fA"} ELSE IF m = "B" THEN {"fB"} ELSE IF m = "D" THEN {"fD"} ELSE {"fC"}]
ReqOf == [m \in Modules |-> IF m = "B" THEN {"A"} ELSE {}]
ClosureOf == [m \in Modules |-> IF m = "A" THEN {"A"} ELSE IF m = "B" THEN {"A", "B"} ELSE IF m = "D" THEN {"D"} ELSE {"C"}]
CoreModules == {"D"}
LockedModules == CoreModules
PlatformClassOf == [m \in Modules |-> IF m = "C" THEN "native-only" ELSE "any"]
NativeOnlyModules == {m \in Modules : PlatformClassOf[m] = "native-only"}
PlatformAllows(m) == ~(Platform = "wasm" /\ m \in NativeOnlyModules)
PlatformOK(S) == \A m \in S : PlatformAllows(m)
ResolveClosure(S) == CoreModules \union UNION {ClosureOf[m] : m \in S}
ConflictWith == [m \in Modules |-> IF m = "B" THEN {"C"} ELSE IF m = "C" THEN {"B"} ELSE {}]
DepOf == [m \in Modules |-> IF m = "A" THEN {"depA"} ELSE IF m = "B" THEN {"depB"} ELSE IF m = "D" THEN {"depD"} ELSE {"depC"}]
LocOf == [m \in Modules |-> IF m = "A" THEN {"locA"} ELSE IF m = "B" THEN {"locB"} ELSE IF m = "D" THEN {"locD"} ELSE {"locC"}]
HostOf == [m \in Modules |-> IF m = "A" THEN {"hostA"} ELSE IF m = "B" THEN {"hostB"} ELSE IF m = "D" THEN {"hostD"} ELSE {"hostC"}]
CmdOf == [m \in Modules |-> IF m = "A" THEN {"cmdA"} ELSE IF m = "B" THEN {"cmdB"} ELSE IF m = "D" THEN {"cmdD"} ELSE {"cmdC"}]
AssetOf == [m \in Modules |-> IF m = "A" THEN {"assetA"} ELSE IF m = "B" THEN {"assetB"} ELSE IF m = "D" THEN {"assetD"} ELSE {"assetC"}]
PageOf == [m \in Modules |-> IF m = "A" THEN {"pageA"} ELSE IF m = "B" THEN {"pageB"} ELSE IF m = "D" THEN {"pageD"} ELSE {"pageC"}]
SrvOf == [m \in Modules |-> IF m = "B" THEN {"srvB"} ELSE {}]
MigOf == [m \in Modules |-> IF m = "A" THEN {"migA"} ELSE IF m = "B" THEN {"migB"} ELSE IF m = "D" THEN {"migD"} ELSE {"migC"}]
CatDeps == {"depCore", "depA", "depB", "depC", "depD"}
CatLocales == {"locCore", "locA", "locB", "locC", "locD"}
CatHosts == {"hostCore", "hostA", "hostB", "hostC", "hostD"}
CatCmds == {"cmdCore", "cmdA", "cmdB", "cmdC", "cmdD"}
CatAssets == {"assetCore", "assetA", "assetB", "assetC", "assetD"}
CatPages == {"pageA", "pageB", "pageC", "pageD"}
CatServers == {"srvB"}
CatMigs == {"migCore", "migA", "migB", "migC", "migD"}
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
CommittedMatchesSnap == selected = snapSelected /\ requested = snapRequested /\ presentFiles = snapPresentFiles /\ owner = snapOwner /\ hashOK = snapHashOK /\ wiredItems = snapWiredItems /\ migTomb = snapMigTomb /\ modState = snapModState
Init ==
    /\ selected = {"D"}
    /\ requested = {"D"}
    /\ presentFiles = {"fCore", "fUser", "fD"}
    /\ owner = DerOwnerFn({"D"})
    /\ hashOK = {"fCore", "fD"}
    /\ wiredItems = DerWiredItems({"D"})
    /\ migTomb = {}
    /\ phase = "idle"
    /\ applyStage = 0
    /\ opKind = "none"
    /\ opModule = "none"
    /\ opForce = FALSE
    /\ touchedFiles = {}
    /\ targetSelected = {"D"}
    /\ targetRequested = {"D"}
    /\ targetMigTomb = {}
    /\ snapSelected = {"D"}
    /\ snapRequested = {"D"}
    /\ snapPresentFiles = {"fCore", "fUser", "fD"}
    /\ snapOwner = DerOwnerFn({"D"})
    /\ snapHashOK = {"fCore", "fD"}
    /\ snapWiredItems = DerWiredItems({"D"})
    /\ snapMigTomb = {}
    /\ probePhase = 0
    /\ baseSelected = {}
    /\ baseMigTomb = {}
    /\ probeBPhase = 0
    /\ baseRequested = {}
    /\ baseMigTombB = {}
    /\ modState = [m \in Modules |-> IF m \in {"D"} THEN "set" ELSE "none"]
    /\ snapModState = [m \in Modules |-> IF m \in {"D"} THEN "set" ELSE "none"]
    /\ npPhase = 0
    /\ npBaseSelected = {"D"}
    /\ npBaseRequested = {"D"}
    /\ npBasePresentFiles = {"fCore", "fUser", "fD"}
    /\ npBaseMigTomb = {}
    /\ npBaseModState = [m \in Modules |-> IF m \in {"D"} THEN "set" ELSE "none"]
Vars == <<selected, requested, presentFiles, owner, hashOK, wiredItems, migTomb, phase, applyStage, opKind, opModule, opForce, touchedFiles, targetSelected, targetRequested, targetMigTomb, snapSelected, snapRequested, snapPresentFiles, snapOwner, snapHashOK, snapWiredItems, snapMigTomb, probePhase, baseSelected, baseMigTomb, probeBPhase, baseRequested, baseMigTombB, modState, snapModState, npPhase, npBaseSelected, npBaseRequested, npBasePresentFiles, npBaseMigTomb, npBaseModState>>
BeginAdd(m, force) ==
    /\ phase = "idle"
    /\ m \in Modules
    /\ m \notin requested
    /\ WellSelected(ResolveClosure(requested \union {m}))
    /\ PlatformOK(ResolveClosure(requested \union {m}))
    /\ (force \/ (({"fCore"} \union UNION {ModFiles[x] : x \in ResolveClosure(requested \union {m}) \ selected}) \cap EditedFiles) = {})
    /\ snapSelected' = selected
    /\ snapRequested' = requested
    /\ snapPresentFiles' = presentFiles
    /\ snapOwner' = owner
    /\ snapHashOK' = hashOK
    /\ snapWiredItems' = wiredItems
    /\ snapMigTomb' = migTomb
    /\ snapModState' = modState
    /\ targetRequested' = requested \union {m}
    /\ targetSelected' = ResolveClosure(requested \union {m})
    /\ targetMigTomb' = migTomb \ DerMigActive(ResolveClosure(requested \union {m}))
    /\ touchedFiles' = {"fCore"} \union UNION {ModFiles[x] : x \in ResolveClosure(requested \union {m}) \ selected}
    /\ phase' = "applying"
    /\ applyStage' = 0
    /\ opKind' = "add"
    /\ opModule' = m
    /\ opForce' = force
    /\ probePhase' = 0
    /\ baseSelected' = selected
    /\ baseMigTomb' = migTomb
    /\ probeBPhase' = 0
    /\ baseRequested' = requested
    /\ baseMigTombB' = migTomb
    /\ npPhase' = 0
    /\ npBaseSelected' = selected
    /\ npBaseRequested' = requested
    /\ npBasePresentFiles' = presentFiles
    /\ npBaseMigTomb' = migTomb
    /\ npBaseModState' = modState
    /\ UNCHANGED <<selected, requested, presentFiles, owner, hashOK, wiredItems, migTomb, modState>>
BeginRemove(m, force) ==
    /\ phase = "idle"
    /\ m \in selected
    /\ m \notin CoreModules
    /\ {x \in requested : x # m /\ m \in ClosureOf[x]} = {}
    /\ WellSelected(ResolveClosure(requested \ {m}))
    /\ (force \/ (({"fCore"} \union UNION {ModFiles[x] : x \in selected \ ResolveClosure(requested \ {m})}) \cap EditedFiles) = {})
    /\ snapSelected' = selected
    /\ snapRequested' = requested
    /\ snapPresentFiles' = presentFiles
    /\ snapOwner' = owner
    /\ snapHashOK' = hashOK
    /\ snapWiredItems' = wiredItems
    /\ snapMigTomb' = migTomb
    /\ snapModState' = modState
    /\ targetRequested' = requested \ {m}
    /\ targetSelected' = ResolveClosure(requested \ {m})
    /\ targetMigTomb' = migTomb \union UNION {MigOf[x] : x \in selected \ ResolveClosure(requested \ {m})}
    /\ touchedFiles' = {"fCore"} \union UNION {ModFiles[x] : x \in selected \ ResolveClosure(requested \ {m})}
    /\ phase' = "applying"
    /\ applyStage' = 0
    /\ opKind' = "remove"
    /\ opModule' = m
    /\ opForce' = force
    /\ probePhase' = IF probePhase = 1 /\ m = "A" THEN 1 ELSE 0
    /\ baseSelected' = IF probePhase = 1 /\ m = "A" THEN baseSelected ELSE selected
    /\ baseMigTomb' = IF probePhase = 1 /\ m = "A" THEN baseMigTomb ELSE migTomb
    /\ probeBPhase' = IF probeBPhase = 1 /\ m = "B" THEN 1 ELSE 0
    /\ baseRequested' = IF probeBPhase = 1 /\ m = "B" THEN baseRequested ELSE requested
    /\ baseMigTombB' = IF probeBPhase = 1 /\ m = "B" THEN baseMigTombB ELSE migTomb
    /\ npPhase' = 0
    /\ npBaseSelected' = selected
    /\ npBaseRequested' = requested
    /\ npBasePresentFiles' = presentFiles
    /\ npBaseMigTomb' = migTomb
    /\ npBaseModState' = modState
    /\ UNCHANGED <<selected, requested, presentFiles, owner, hashOK, wiredItems, migTomb, modState>>
BeginRemoveWithDependents(m, force) ==
    /\ phase = "idle"
    /\ m \in selected
    /\ m \notin CoreModules
    /\ WellSelected(ResolveClosure(requested \ {x \in requested : x = m \/ m \in ClosureOf[x]}))
    /\ (force \/ (({"fCore"} \union UNION {ModFiles[x] : x \in selected \ ResolveClosure(requested \ {x \in requested : x = m \/ m \in ClosureOf[x]})}) \cap EditedFiles) = {})
    /\ snapSelected' = selected
    /\ snapRequested' = requested
    /\ snapPresentFiles' = presentFiles
    /\ snapOwner' = owner
    /\ snapHashOK' = hashOK
    /\ snapWiredItems' = wiredItems
    /\ snapMigTomb' = migTomb
    /\ snapModState' = modState
    /\ targetRequested' = requested \ {x \in requested : x = m \/ m \in ClosureOf[x]}
    /\ targetSelected' = ResolveClosure(requested \ {x \in requested : x = m \/ m \in ClosureOf[x]})
    /\ targetMigTomb' = migTomb \union UNION {MigOf[x] : x \in selected \ ResolveClosure(requested \ {x \in requested : x = m \/ m \in ClosureOf[x]})}
    /\ touchedFiles' = {"fCore"} \union UNION {ModFiles[x] : x \in selected \ ResolveClosure(requested \ {x \in requested : x = m \/ m \in ClosureOf[x]})}
    /\ phase' = "applying"
    /\ applyStage' = 0
    /\ opKind' = "remove"
    /\ opModule' = m
    /\ opForce' = force
    /\ probePhase' = IF probePhase = 1 /\ m = "A" THEN 1 ELSE 0
    /\ baseSelected' = IF probePhase = 1 /\ m = "A" THEN baseSelected ELSE selected
    /\ baseMigTomb' = IF probePhase = 1 /\ m = "A" THEN baseMigTomb ELSE migTomb
    /\ probeBPhase' = IF probeBPhase = 1 /\ m = "B" THEN 1 ELSE 0
    /\ baseRequested' = IF probeBPhase = 1 /\ m = "B" THEN baseRequested ELSE requested
    /\ baseMigTombB' = IF probeBPhase = 1 /\ m = "B" THEN baseMigTombB ELSE migTomb
    /\ npPhase' = 0
    /\ npBaseSelected' = selected
    /\ npBaseRequested' = requested
    /\ npBasePresentFiles' = presentFiles
    /\ npBaseMigTomb' = migTomb
    /\ npBaseModState' = modState
    /\ UNCHANGED <<selected, requested, presentFiles, owner, hashOK, wiredItems, migTomb, modState>>
BeginRegen(force) ==
    /\ phase = "idle"
    /\ (force \/ ((DerFiles(selected) \ {"fUser"}) \cap EditedFiles) = {})
    /\ snapSelected' = selected
    /\ snapRequested' = requested
    /\ snapPresentFiles' = presentFiles
    /\ snapOwner' = owner
    /\ snapHashOK' = hashOK
    /\ snapWiredItems' = wiredItems
    /\ snapMigTomb' = migTomb
    /\ snapModState' = modState
    /\ targetRequested' = requested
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
    /\ probeBPhase' = 0
    /\ baseRequested' = requested
    /\ baseMigTombB' = migTomb
    /\ npPhase' = 0
    /\ npBaseSelected' = selected
    /\ npBaseRequested' = requested
    /\ npBasePresentFiles' = presentFiles
    /\ npBaseMigTomb' = migTomb
    /\ npBaseModState' = modState
    /\ UNCHANGED <<selected, requested, presentFiles, owner, hashOK, wiredItems, migTomb, modState>>
FixFile ==
    \E f \in AllFiles :
        /\ phase = "applying"
        /\ applyStage = 0
        /\ ((f \in presentFiles /\ owner[f] # DerOwnerFn(targetSelected)[f]) \/ (f \in presentFiles /\ f \notin DerFiles(targetSelected)) \/ (f \notin presentFiles /\ f \in DerFiles(targetSelected)))
        /\ presentFiles' = IF f \in DerFiles(targetSelected) THEN presentFiles \union {f} ELSE presentFiles \ {f}
        /\ owner' = [x \in AllFiles |-> IF x = f THEN DerOwnerFn(targetSelected)[f] ELSE owner[x]]
        /\ hashOK' = IF f \in DerFiles(targetSelected) THEN hashOK \union {f} ELSE hashOK \ {f}
        /\ UNCHANGED <<selected, requested, wiredItems, migTomb, phase, applyStage, opKind, opModule, opForce, touchedFiles, targetSelected, targetRequested, targetMigTomb, snapSelected, snapRequested, snapPresentFiles, snapOwner, snapHashOK, snapWiredItems, snapMigTomb, probePhase, baseSelected, baseMigTomb, probeBPhase, baseRequested, baseMigTombB, modState, snapModState, npPhase, npBaseSelected, npBaseRequested, npBasePresentFiles, npBaseMigTomb, npBaseModState>>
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
        /\ UNCHANGED <<selected, requested, presentFiles, owner, wiredItems, migTomb, phase, applyStage, opKind, opModule, opForce, touchedFiles, targetSelected, targetRequested, targetMigTomb, snapSelected, snapRequested, snapPresentFiles, snapOwner, snapHashOK, snapWiredItems, snapMigTomb, probePhase, baseSelected, baseMigTomb, probeBPhase, baseRequested, baseMigTombB, modState, snapModState, npPhase, npBaseSelected, npBaseRequested, npBasePresentFiles, npBaseMigTomb, npBaseModState>>
FixWiredItem ==
    \E i \in AllWiredItems :
        /\ phase = "applying"
        /\ applyStage >= 1
        /\ applyStage <= 8
        /\ applyStage = StageOfItem(i)
        /\ ((i \in wiredItems /\ i \notin TargetWiredItems) \/ (i \notin wiredItems /\ i \in TargetWiredItems))
        /\ wiredItems' = IF i \in TargetWiredItems THEN wiredItems \union {i} ELSE wiredItems \ {i}
        /\ UNCHANGED <<selected, requested, presentFiles, owner, hashOK, migTomb, phase, applyStage, opKind, opModule, opForce, touchedFiles, targetSelected, targetRequested, targetMigTomb, snapSelected, snapRequested, snapPresentFiles, snapOwner, snapHashOK, snapWiredItems, snapMigTomb, probePhase, baseSelected, baseMigTomb, probeBPhase, baseRequested, baseMigTombB, modState, snapModState, npPhase, npBaseSelected, npBaseRequested, npBasePresentFiles, npBaseMigTomb, npBaseModState>>
AdvanceStage ==
    /\ phase = "applying"
    /\ applyStage < 9
    /\ StageMatches(applyStage)
    /\ applyStage' = applyStage + 1
    /\ UNCHANGED <<selected, requested, presentFiles, owner, hashOK, wiredItems, migTomb, phase, opKind, opModule, opForce, touchedFiles, targetSelected, targetRequested, targetMigTomb, snapSelected, snapRequested, snapPresentFiles, snapOwner, snapHashOK, snapWiredItems, snapMigTomb, probePhase, baseSelected, baseMigTomb, probeBPhase, baseRequested, baseMigTombB, modState, snapModState, npPhase, npBaseSelected, npBaseRequested, npBasePresentFiles, npBaseMigTomb, npBaseModState>>
Commit ==
    /\ phase = "applying"
    /\ applyStage = 9
    /\ DiskMatchesTarget
    /\ selected' = targetSelected
    /\ requested' = targetRequested
    /\ migTomb' = targetMigTomb
    /\ modState' = [x \in Modules |-> IF x \in targetSelected THEN "set" ELSE "none"]
    /\ phase' = "idle"
    /\ applyStage' = 0
    /\ opKind' = "none"
    /\ opModule' = "none"
    /\ opForce' = FALSE
    /\ touchedFiles' = {}
    /\ probePhase' = IF probePhase = 0 /\ opKind = "add" /\ opModule = "A" /\ "A" \notin baseSelected THEN 1 ELSE IF probePhase = 1 /\ opKind = "remove" /\ opModule = "A" THEN 2 ELSE probePhase
    /\ probeBPhase' = IF probeBPhase = 0 /\ opKind = "add" /\ opModule = "B" THEN 1 ELSE IF probeBPhase = 1 /\ opKind = "remove" /\ opModule = "B" THEN 2 ELSE probeBPhase
    /\ npPhase' = 0
    /\ npBaseSelected' = targetSelected
    /\ npBaseRequested' = targetRequested
    /\ npBasePresentFiles' = presentFiles
    /\ npBaseMigTomb' = targetMigTomb
    /\ npBaseModState' = [x \in Modules |-> IF x \in targetSelected THEN "set" ELSE "none"]
    /\ UNCHANGED <<presentFiles, owner, hashOK, wiredItems, targetSelected, targetRequested, targetMigTomb, snapSelected, snapRequested, snapPresentFiles, snapOwner, snapHashOK, snapWiredItems, snapMigTomb, baseSelected, baseMigTomb, baseRequested, baseMigTombB, snapModState>>
Fail ==
    /\ phase = "applying"
    /\ phase' = "recovering"
    /\ UNCHANGED <<selected, requested, presentFiles, owner, hashOK, wiredItems, migTomb, applyStage, opKind, opModule, opForce, touchedFiles, targetSelected, targetRequested, targetMigTomb, snapSelected, snapRequested, snapPresentFiles, snapOwner, snapHashOK, snapWiredItems, snapMigTomb, probePhase, baseSelected, baseMigTomb, probeBPhase, baseRequested, baseMigTombB, modState, snapModState, npPhase, npBaseSelected, npBaseRequested, npBasePresentFiles, npBaseMigTomb, npBaseModState>>
Recover ==
    /\ phase = "recovering"
    /\ selected' = snapSelected
    /\ requested' = snapRequested
    /\ presentFiles' = snapPresentFiles
    /\ owner' = snapOwner
    /\ hashOK' = snapHashOK
    /\ wiredItems' = snapWiredItems
    /\ migTomb' = snapMigTomb
    /\ modState' = snapModState
    /\ phase' = "idle"
    /\ applyStage' = 0
    /\ opKind' = "none"
    /\ opModule' = "none"
    /\ opForce' = FALSE
    /\ touchedFiles' = {}
    /\ npPhase' = 0
    /\ npBaseSelected' = snapSelected
    /\ npBaseRequested' = snapRequested
    /\ npBasePresentFiles' = snapPresentFiles
    /\ npBaseMigTomb' = snapMigTomb
    /\ npBaseModState' = snapModState
    /\ targetSelected' = snapSelected
    /\ targetRequested' = snapRequested
    /\ targetMigTomb' = snapMigTomb
    /\ UNCHANGED <<snapSelected, snapRequested, snapPresentFiles, snapOwner, snapHashOK, snapWiredItems, snapMigTomb, probePhase, baseSelected, baseMigTomb, probeBPhase, baseRequested, baseMigTombB, snapModState>>
UserEdit ==
    \E f \in AllFiles :
        /\ phase = "idle"
        /\ f \in hashOK
        /\ owner[f] \in Modules \union {"core"}
        /\ hashOK' = hashOK \ {f}
        /\ UNCHANGED <<selected, requested, presentFiles, owner, wiredItems, migTomb, phase, applyStage, opKind, opModule, opForce, touchedFiles, targetSelected, targetRequested, targetMigTomb, snapSelected, snapRequested, snapPresentFiles, snapOwner, snapHashOK, snapWiredItems, snapMigTomb, probePhase, baseSelected, baseMigTomb, probeBPhase, baseRequested, baseMigTombB, modState, snapModState, npPhase, npBaseSelected, npBaseRequested, npBasePresentFiles, npBaseMigTomb, npBaseModState>>
NoopAdd(m) ==
    /\ phase = "idle"
    /\ m \in requested
    /\ npPhase' = 1
    /\ npBaseSelected' = selected
    /\ npBaseRequested' = requested
    /\ npBasePresentFiles' = presentFiles
    /\ npBaseMigTomb' = migTomb
    /\ npBaseModState' = modState
    /\ UNCHANGED <<selected, requested, presentFiles, owner, hashOK, wiredItems, migTomb, phase, applyStage, opKind, opModule, opForce, touchedFiles, targetSelected, targetRequested, targetMigTomb, snapSelected, snapRequested, snapPresentFiles, snapOwner, snapHashOK, snapWiredItems, snapMigTomb, snapModState, modState, probePhase, baseSelected, baseMigTomb, probeBPhase, baseRequested, baseMigTombB>>
NoopRemove(m) ==
    /\ phase = "idle"
    /\ m \notin selected
    /\ npPhase' = 1
    /\ npBaseSelected' = selected
    /\ npBaseRequested' = requested
    /\ npBasePresentFiles' = presentFiles
    /\ npBaseMigTomb' = migTomb
    /\ npBaseModState' = modState
    /\ UNCHANGED <<selected, requested, presentFiles, owner, hashOK, wiredItems, migTomb, phase, applyStage, opKind, opModule, opForce, touchedFiles, targetSelected, targetRequested, targetMigTomb, snapSelected, snapRequested, snapPresentFiles, snapOwner, snapHashOK, snapWiredItems, snapMigTomb, snapModState, modState, probePhase, baseSelected, baseMigTomb, probeBPhase, baseRequested, baseMigTombB>>
Next ==
    \/ (\E m \in Modules : BeginAdd(m, FALSE) \/ BeginAdd(m, TRUE) \/ BeginRemove(m, FALSE) \/ BeginRemove(m, TRUE) \/ BeginRemoveWithDependents(m, FALSE) \/ BeginRemoveWithDependents(m, TRUE))
    \/ BeginRegen(FALSE)
    \/ BeginRegen(TRUE)
    \/ (\E m \in Modules : NoopAdd(m) \/ NoopRemove(m))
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
    /\ requested \in SUBSET Modules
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
    /\ targetRequested \in SUBSET Modules
    /\ targetMigTomb \in SUBSET (CatMigs \ {"migCore"})
    /\ snapSelected \in SUBSET Modules
    /\ snapRequested \in SUBSET Modules
    /\ snapPresentFiles \in SUBSET AllFiles
    /\ snapOwner \in [AllFiles -> (Modules \union {"core", "user", "none"})]
    /\ snapHashOK \in SUBSET AllFiles
    /\ snapWiredItems \in SUBSET AllWiredItems
    /\ snapMigTomb \in SUBSET (CatMigs \ {"migCore"})
    /\ probePhase \in {0, 1, 2}
    /\ baseSelected \in SUBSET Modules
    /\ baseMigTomb \in SUBSET (CatMigs \ {"migCore"})
    /\ probeBPhase \in {0, 1, 2}
    /\ baseRequested \in SUBSET Modules
    /\ baseMigTombB \in SUBSET (CatMigs \ {"migCore"})
    /\ modState \in [Modules -> {"none", "set"}]
    /\ snapModState \in [Modules -> {"none", "set"}]
    /\ npPhase \in {0, 1}
    /\ npBaseSelected \in SUBSET Modules
    /\ npBaseRequested \in SUBSET Modules
    /\ npBasePresentFiles \in SUBSET AllFiles
    /\ npBaseMigTomb \in SUBSET (CatMigs \ {"migCore"})
    /\ npBaseModState \in [Modules -> {"none", "set"}]
SelectedIsClosure == selected = ResolveClosure(requested)
SnapshotSelectedIsClosure == snapSelected = ResolveClosure(snapRequested)
TargetSelectedIsClosure == targetSelected = ResolveClosure(targetRequested)
RequiresClosureSelected == \A m \in selected : ClosureOf[m] \subseteq selected
ConflictFree == \A m \in selected : ConflictWith[m] \cap selected = {}
CoreUserAlways == "fCore" \in presentFiles /\ "fUser" \in presentFiles /\ owner["fCore"] = "core" /\ owner["fUser"] = "user"
HashSound == hashOK \subseteq {f \in presentFiles : owner[f] \in Modules \union {"core"}}
SnapshotSelectedHeld == ((phase = "applying" \/ phase = "recovering") => (selected = snapSelected /\ requested = snapRequested /\ migTomb = snapMigTomb))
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
RoundTripB == ((probeBPhase = 2 /\ phase = "idle") => (requested = baseRequested /\ selected = ResolveClosure(baseRequested) /\ presentFiles = DerFiles(ResolveClosure(baseRequested)) /\ owner = DerOwnerFn(ResolveClosure(baseRequested)) /\ wiredItems = (DerWiredItems(ResolveClosure(baseRequested)) \union migTomb) /\ migTomb = ((baseMigTombB \union MigOf["B"] \union (IF "A" \in ResolveClosure(baseRequested) THEN {} ELSE MigOf["A"])) \ DerMigActive(ResolveClosure(baseRequested)))))
CoreHeld == CoreModules \subseteq selected /\ CoreModules \subseteq requested
CoreTargetHeld == (phase # "idle" => CoreModules \subseteq targetSelected)
RemoveNotCore == (phase = "applying" /\ opKind = "remove" => opModule \notin CoreModules)
PlatformSelectedOK == PlatformOK(selected)
PlatformTargetOK == (phase # "idle" => PlatformOK(targetSelected))
PlatformSnapOK == PlatformOK(snapSelected)
ModStateMatchesSelected == \A m \in Modules : (modState[m] = "set" <=> m \in selected)
ModStateHeld == ((phase = "applying" \/ phase = "recovering") => modState = snapModState)
SnapModStateMatches == \A m \in Modules : (snapModState[m] = "set" <=> m \in snapSelected)
NoopLeavesCommitted == ((npPhase = 1 /\ phase = "idle") => (selected = npBaseSelected /\ requested = npBaseRequested /\ presentFiles = npBasePresentFiles /\ migTomb = npBaseMigTomb /\ modState = npBaseModState))
RollbackAfterFail == [](phase = "recovering" => <>(phase = "idle" /\ CommittedMatchesSnap))
EventuallyIdleAfterApplying == [](phase = "applying" => <>(phase = "idle"))
====
