//! Style guide snippets, showing the style applied to sample code. Not compiled. One shape per
//! block, smallest first.
//! Lines starting with `// #` describe the sample; every other comment is part of the sample.

// # single-statement body: the closing brace rides on the statement line
if ( context.PreCheck != Reason::None )
{   return Decision::Refused(context.PreCheck); }

// # multi-statement body: the closing brace on its own line
if IsCounter(target, lastAttacker)
{   state.CounterCount += 1;
    state.LastCounterMs = tMs;
}

// # else on its own line
if IsCounter(target, lastAttacker)
{   state.CounterCount += 1; }
else
{   state.AttackCount += 1; }

// # else if chain
if ( inputDevice == kDeviceGamepad )
{   idleMs = tMs - lastStickMs; }
else if ( player.LastInputMs == 0 )
{   idleMs = -1; }
else
{   idleMs = tMs - player.LastInputMs; }

// # multi-statement if / else chain
if ( context.PreCheck != Reason::None )
{   bHasQueued = false;
    reason = context.PreCheck;
}
else if ( context.SecondsLeftInRound < kNoAttackBelowS )
{   bHasQueued = false;
    reason = Reason::RoundEnding;
}
else
{   bHasQueued = queuedWeapon.is_some();
    reason = Reason::None;
}

// # comparisons use only < and <=, never > or >=: the smaller side is always on the left
if ( maxAttacks <= attackCount )
{   return Decision::Refused(Reason::MaxAttacks); }

// # one-line if on a let: stays on the let line while the trimmed line fits in 80 columns
let action: Action = if ( weapon == Weapon::Melee ) { Action::Strike } else { Action::Shoot };

// # one-line if on a let, trimmed line over 80 columns: break after the =, one indent
let secondsLeftFloored: f64 =
    if ( kMinSecondsLeft < secondsLeft ) { secondsLeft } else { kMinSecondsLeft };

// # if on a let producing several values: always multi-line, one branch per line;
// # tuple values and tuple patterns are spaced inside the parentheses, tuple types are not;
// # in a pattern (match arm, if let, let ... else) Ok, Err and Any are spaced inside: Any( value );
// # constructing a value is a call and stays tight: Any(target), Err(Reason::NoTarget), EntityId(7)
let ( attackCount, maxAttacks, lastAttackMs ): (u16, u16, Ms) =
    if bCounter
    {   ( state.CounterCount, kMaxCounters, state.LastCounterMs ) }
    else
    {   ( state.AttackCount, kMaxAttacks, state.LastAttackMs ) };

// # multi-line match on a let
let ( weapon, target ): (Weapon, EntityId) =
    match BestTarget(context, kMinHitChance, tuning.RangeMin, kRangeMax)
    {   Ok( chosen ) => chosen,
        Err( reason ) => return Decision::Refused(reason),
    };

// # a function ending in a match: explicit return, the match on the next line
pub fn Evaluate(context: &CombatContext, state: &State) -> Decision
{   //
    ...
    return
        match queuedAttack
        {   None => StartAttack(context, state, action, target),
            Any( queued ) => RetargetQueued(context, &queued, action, target),
        };
}

// # variant in a pattern (spaced) and as a constructor (tight)
match NearestEnemy(context.Position, context.Enemies)
{   Any( found ) => return Any(found),
    None => return Err(Reason::NoTarget),
}

// # match with block arms: if one arm needs braces, every arm in that match uses them
match weapon
{   Weapon::Melee =>
    {   stats.MeleeHits += hitCount; }
    Weapon::Ranged =>
    {   stats.RangedHits += hitCount;
        stats.LastRangedMs = tMs;
    }
}

// # closures: an anonymous function written inline, |parameters| body. The parameter list sits
// # between pipes and the body is one expression (one line) or a block (function shape, no
// # comment line). Used with iterator adapters like map/filter/find and with and_then on Option.
let queuedWeapon: Option<Weapon> = queuedMelee.or(queuedRanged).map( |queuedAttack| { queuedAttack.Weapon });
let scene: Option<&SceneHandle> = self.Scenes.iter().find( |scene| { scene.Name == sceneName });
let unitThreats: Vec<f32> = units.iter().map( |unit|
    {   let missingHealth: f32 = unit.MaxHealth - unit.Health;
        missingHealth * threatPerHealth
    }).collect();

// # let ... else, path change: two lines
let Any( prefab ) = spawnName.and_then( |name| { PrefabOfName(name, &assets.Prefabs) })
    else { continue; };

// # let ... else, value-producing return: else, return and match each start a line
let Any(( weapon, target )) = wantedAttack
    else
    {   return
            match queuedWeapon
            {   Any( heldWeapon ) if StillInRange(context.Position, context.Enemies, heldWeapon) =>
                    Decision::Refused(Reason::Queued),
                Any( _ ) => Decision::Cancel(Reason::NoTarget),
                None => Decision::Refused(Reason::NoTarget),
            }
    };

// # loop with if let
for frame in ( endFrame.saturating_sub(kHistoryFrames)..endFrame )
{   if let Any( value ) = self.Get(frame)
    {   sum += value;
        count += 1;
    }
}

// # loop with index, unit
for ( index, unit ) in ( units.iter().enumerate() )
{   ... }

// # function: the opening brace line always carries a comment about the function (empty when there is
// # nothing to say), so a function body is told apart from data at a glance; the body starts below
pub fn NoteAttack(state: &mut State, tMs: Ms, target: EntityId, lastAttacker: Option<EntityId>)
{   // counts a started attack as normal or counter, by who hit the unit last
    let bCounter: bool = IsCounter(target, lastAttacker);
    if bCounter
    {   state.CounterCount += 1;
        state.LastCounterMs = tMs;
    }
    else
    {   state.AttackCount += 1;
        state.LastAttackMs = tMs;
    }
}

// # function with a one-expression body and no opening comment: a one-line body is the only place
// # a tail expression (no semicolon) may stand as the return value
pub const fn Refused(reason: Reason) -> Decision
{   //
    Decision { Action: Action::None, Target: EntityId::NONE, Reason: reason }
}

// # any longer function ends with an explicit return statement
pub fn FrameTimeKnown(&self, endFrame: u32) -> (f64, u32)
{   // the frame times already recorded in the history, summed and counted
    let mut sum: f64 = 0.0;
    let mut count: u32 = 0;
    for frame in ( endFrame.saturating_sub(kHistoryFrames)..endFrame )
    {   if let Any( value ) = self.Get(frame)
        {   sum += value;
            count += 1;
        }
    }

    return ( sum, count );
}

// # struct literal, multi-line: data braces are Allman, the brace alone on its line
SpawnRecord
{
    Prefab: prefab,
    Team: team,
    SpawnedMs: tMs,
    Killer: None,
}

// # struct definition, grouped fields. A // line on its own is a group heading. Most fields carry
// # no comment: the name and type say enough. A short note on the same line gives one small fact
// # the name cannot carry; it is a plain //, never ///, which would document the next field, and
// # notes align in a column within a group. A /// block above is kept for a field that is easy
// # to misuse, and a blank line stands before it.
pub struct State
{
    // normal attacks
    pub AttackCount: u16,
    pub LastAttackMs: Ms,       // 0 = never

    // counterattacks
    pub CounterCount: u16,
    pub LastCounterMs: Ms,      // 0 = never

    /// The attacker this unit must answer before it picks a target of its own. A second hit
    /// replaces the first, so the unit answers whoever hit it last.
    pub PendingCounter: Option<EntityId>,
}

// # the brace-line comment is the gist of the body in one plain sentence, for the reader of the
// # body; when the /// above already reads at a glance it gives the one fact that explains the
// # body instead, or stays empty. A blank line separates it from the first step. Newlines then
// # break the body into logical steps: one blank line between steps, none before the closing
// # brace. A step is the lets that feed one result plus the check or use of that result, so a
// # gate sits at the end of the step it tests. A step may hold several fragments separated by
// # blank lines; the step, not the fragment, gets the comment, and steps are numbered. The
// # return fragment (the let that composes the return value, then the return) is separated from
// # the last step by a blank line. The /// block above the signature faces the caller: what the
// # function promises and needs, not a walk through the body. STYLE.md "Comments" has the rules.

/// A normal attack hits the unit's chosen target; a counterattack answers a hit the unit just
/// took, so it needs a hit chance at or above `kCounterMinHitChance` and gets its own cap and
/// spacing. Pure: the combat system applies the decision and calls `NoteAttack` once the swing
/// starts.
pub fn Evaluate(context: &CombatContext, tuning: &Tuning, state: &State) -> Decision
{   // attacks the better target unless a gate, an unlikely counter or the pacing refuses it

    // 1. the combat system's pre-check wins
    if ( context.PreCheck != Reason::None )
    {   return Decision::Refused(context.PreCheck); }

    // 2. the target: candidates by range and line of sight, then the one with less health
    let ( weapon, target ): (Weapon, EntityId) =
        match BestTarget(context, kMinHitChance, tuning.RangeMin, kRangeMax)
        {   Ok( chosen ) => chosen,
            Err( reason ) => return Decision::Refused(reason),
        };

    // 3. a counterattack is thrown off balance, so it needs a likely hit
    let bCounter: bool = IsCounter(target, context.LastAttacker);
    if ( bCounter && context.HitChance(weapon) < kCounterMinHitChance )
    {   return Decision::Refused(Reason::Unlikely); }

    // 4. the counterattack has its own cap and spacing
    let ( attackCount, maxAttacks, lastAttackMs ): (u16, u16, Ms) =
        if bCounter
        {   ( state.CounterCount, kMaxCounters, state.LastCounterMs ) }
        else
        {   ( state.AttackCount, kMaxAttacks, state.LastAttackMs ) };

    // 5. pacing: the per-round cap, then the gap since the last attack on this path
    if ( maxAttacks <= attackCount )
    {   return Decision::Refused(Reason::MaxAttacks); }

    let bAttackedBefore: bool = lastAttackMs != 0;
    if ( bAttackedBefore && context.TMs - lastAttackMs < kSpacingS * 1000 )
    {   return Decision::Refused(Reason::Spacing); }

    // 6. attack the chosen target; the combat system starts the swing on this frame
    let action: Action = if ( weapon == Weapon::Melee ) { Action::Strike } else { Action::Shoot };
    return Decision { Action: action, Target: target, Reason: Reason::None };
}

// # a longer step becomes a helper when it passes about twelve lines; the step keeps its comment
// # and calls the helper. Below, the world's tick is a list of named steps.

/// Runs once per frame. Clock and pause go first so every later step sees the same time and
/// pause state; nothing here blocks or allocates.
pub fn Tick(world: &mut World, nowMs: Ms)
{   // advances the round, lets every unit decide, then writes out what happened

    // 1. clock and pause first, so every later step sees the same time and pause state
    AdvanceClock(world, nowMs);
    ExpirePauseAndApply(world, nowMs);

    // 2. the round: spawn points are fixed once, then checked against the level's bounds
    FixSpawnPoints(world, nowMs);
    CheckSpawnsAgainstBounds(world, nowMs);
    RunRoundTimers(world, nowMs);

    // 3. every unit decides, then the world acts on the decision
    let tickValues: TickValues = BuildTickValues(world, nowMs);
    for ( unitIndex, unit ) in ( world.Units.iter_mut().enumerate() )
    {   let decision: Decision = EvaluateUnit(unit, &tickValues);
        Act(world, unitIndex, decision, nowMs);
    }

    // 4. housekeeping: health bars, frame timing and the replay snapshot
    TickHousekeeping(world, nowMs);
    WriteHealthBars(world, nowMs);
    WriteFrameTiming(world, nowMs);
    WriteSnapshot(world, nowMs);
}
