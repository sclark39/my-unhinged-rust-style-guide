# Rust style guide

Write Rust for maintainers who know programming but may be learning Rust. Prioritize readable
behavior, explicit control flow, descriptive names, and straightforward data structures. Use
shorthand and abstractions when they make the code easier to understand, rather than simply making
it shorter.

## Naming

| Kind | Convention | Example |
|---|---|---|
| Methods and free functions | `CamelCase` | `CalculateDamage()` |
| Struct fields | `CamelCase` | `MoveSpeed` |
| Local variables and parameters | `camelCase` | `damageAmount` |
| Tuning and balance values (`const`, `static`, config defaults) | `kName` | `kBaseDamage` |
| Booleans (fields, locals, parameters) | `bName` | `bIsActive` |
| Types, traits, enums, enum variants | `CamelCase` (Rust default) | `SpawnPoint`, `Weapon::Melee` |
| Modules, files, crates | `snake_case` (Rust default, required by cargo) | `combat/damage.rs` |

The `b` and `k` prefixes take precedence over ordinary casing rules. `k` describes a value's role
and expected stability; it does not require compile-time constness. A method that returns a bool is
a method (`IsEmpty()`), not a boolean variable.

Names say what a value is, in words a new maintainer can read without the spec open:

- no abbreviations except the unit suffixes below and the symbols the project's own model or specification defines (a physics step's `dt` and `g`), and those only in the model's code and in names that pair with them (`FixedDt`);
- a quantity carries its unit as a suffix: `Ms`, `S` (seconds), `Us`, `Ns`, `Hz`, `Deg`, `Px` (`CooldownS`, `tMs`, `TurnRateDeg`, `RespawnMinMs`);
- a number of things ends in `Count` (`HitCount`, `UnitCount`), a position in an array ends in `Index` (`unitIndex`, `waveIndex`), a unix second ends in `Second` or `Seconds` (`savedSeconds`, `endSecond`);
- a probability is `Probability`, not `P`; a distance is `Distance` or the `Meters` type, never both in one struct; generic slots (`Value1`, `Extra2`, `a`, `b`) are not names.

The present case of `Option` is written `Any(value)`, never `Some(value)`. The alias is one line in
the core crate's `lib.rs` (`pub use std::option::Option::Some as Any;`); every file that constructs
or matches it imports `use crate::Any;` (`use game_core::Any;` in the other crates). It works in
expressions and patterns alike (`if let Any(held) = heldWeapon`). `None`, `.is_some()` and
`.is_none()` are unchanged, and `std::any::Any` is not used anywhere, so the name is free.

Exceptions imposed by the language and libraries, kept as-is:

- methods required by a std or third-party trait keep the trait's name (`fmt`, `default`, `add`, `drop`, `deserialize`, `main`);
- associated sentinel constants on a type keep Rust's `SCREAMING_CASE` (`Vec2::ZERO`, `EntityId::NONE`, `Team::ALL`);
- Postgres column names stay `snake_case` because Postgres folds unquoted identifiers to lower case; record fields are mapped to columns by hand, there is no attribute glue.

There is one name per thing. Configuration keys in TOML are the Rust field names themselves
(`RespawnMinMs = 900`, `bEnabled = false`, `[Defaults.Combat]`, `[Units.archer.Attack]`), enum
values in TOML are the variant names (`Mode = "Sandbox"`, `Weapons = ["Melee", "Ranged"]`), and a
JSON copy of the config uses the same keys. No `#[serde(rename)]` or `rename_all` attribute exists
in the workspace. The JSON of external APIs is read by key, never mapped onto a struct, so foreign
names stay at the boundary: on a hot path through a borrowing scanner, elsewhere from a
`serde_json::Value`.

### Deterministic renames across module boundaries

So that code in one module can predict a name defined in another, public items are renamed
mechanically:

- a `snake_case` function or field becomes `CamelCase` by capitalising each part: `now_ms` -> `NowMs`, `try_push` -> `TryPush`, `max_health` -> `MaxHealth`, `hit_count` -> `HitCount`;
- a boolean field or parameter gets the `b` prefix on that result: `enabled` -> `bEnabled`, `is_live` -> `bIsLive`, `shadow` -> `bShadow`;
- a `SCREAMING_CASE` tuning constant becomes `k` + `CamelCase`: `RESPAWN_DELAY_MS` -> `kRespawnDelayMs`, `RING_CAPACITY` -> `kRingCapacity`.

Private items and locals are renamed freely for clarity: expand abbreviations (`ui` -> `unitIndex`,
`pos` -> `position`, `dmg` -> `damageAmount`, `vel` -> `velocity`, `eid` -> `entityId`), and give a
condition or calculation a name when the name explains it.

### A name's length follows the function's weight

Most functions are safe to call from anywhere and keep a short name (`Clamp`, `IsEmpty`,
`Evaluate`). A name grows with how complex the function is and how much a caller can get wrong, so
a long name at a call site means "look before you use this". The contrast is the signal: when every
name is long, none of them warns.

Whatever the name says must be durable, meaning true for as long as the function keeps that name.
The test: if this word stopped being true, would it still be the same function? The answer depends
on the function's level.

- **A function callers reach for by purpose** is named for the purpose (`ChooseTargetEnemy`). How it chooses can change underneath it without any caller caring, so the method stays out of the name.
- **A specific helper** is named for exactly what it does (`PickLeastHitEnemyThenNearest`). The method is its identity: a different rule is a different helper, and the function that calls it switches to the new one.
- **A technique** goes in the name only where the technique is the point. `RaycastFirstHit` suits a fine-grained query that is a raycast by definition. A function that may become a sphere cast is named for what it finds (`FindFirstObstacle`).
- **Effects the caller cannot see** are durable at every level: what is destroyed, what blocks, what may fail silently.

| Short name | Name that earns its length | What the caller learns |
|---|---|---|
| `Save(slot)` | `OverwriteSaveSlot(slot)` | the old save is gone |
| `Send(packet)` | `SendUnreliable(packet)` | it may be dropped or reordered |
| `LoadLevel(name)` | `LoadLevelBlocking(name)` | the frame stalls until it returns |
| `Despawn(entity)` | `DespawnAndInvalidateHandles(entity)` | existing handles are now dead |

The more places call a function, the more durable its name must be, because a rename touches every
one of them.

Shorter stays the default for three reasons: a short name reads at a glance, it leaves the logic of
the calling line in view, and it has fewer words that can stop being true. Short means few words,
never shortened ones. A long call goes on its own `let` line with a named result, so it does not
bury the logic around it. Where the compiler can enforce the hazard (a parameter type,
`#[must_use]`), it does so as well as the name.

### Keeping names true

A name is a claim nothing checks, and the one readers trust most, so it matters more than any
comment. A change that alters what a function, field or variable name promises renames it in the
same change. A long name is reviewed like any other claim: the body must do what the name says.

## Shape

- Prefer ordinary `for`/`while` loops over iterator chains longer than one adapter.
- Use `match` when explicit cases clarify behaviour; use `if let`, `let ... else` and `?` when they simplify the surrounding logic.
- Use `.is_some()` / `.is_none()` for existence checks; pattern-match when the contained value is used.
- Never compare with `>` or `>=`. Write every ordering comparison with `<` or `<=`, so the smaller side is always on the left and it reads left to right like a number line: `kMinSecondsLeft < secondsLeft`, `maxAttacks <= attackCount`, `0 < hitCount`. A cast on the left needs parentheses, `(hitCount as u32) < hitLimit`, because Rust reads `u32 <` as the start of a generic type.
- Give intermediate results names instead of nesting calls; one `format!` per row column group is better than one 300-character line.
- Write the type on a `let` when inference would hide useful information (a numeric unit, an `Option`, a container of what).
- Keep ownership, borrowing, error handling and side effects visible: no hidden `clone()` in a chain, no `unwrap()` outside tests without a comment saying why it cannot fail.
- Introduce traits, generics and macros only to solve a concrete problem. A macro that wraps control flow (a select loop) hides the behaviour it should show: write the loop.
- A helper function exists because it is called from more than one place or because a step outgrew about twelve lines, never to hide a single use behind a name.
- The present case of `Option` is written `Any(value)`, never `Some(value)`: the core crate's `lib.rs` re-exports the variant (`pub use std::option::Option::Some as Any;`) and every file that uses it imports `use crate::Any;` (`use game_core::Any;` in the other crates).

## Layout

`STYLE_SAMPLES.rs` in this directory is the reference: one agreed sample per shape, with `// #`
lines describing each. When this text and that file disagree, the file wins. The rules it shows:

### Braces

- Code blocks are Horstmann: the opening brace stands on its own line and the first statement shares it (`{   state.AttackCount += 1;`). Closing braces align with the opening keyword.
- A block holding one statement closes on that statement's line: `{   return Decision::Refused(reason); }`. A block holding several closes on its own line.
- `else` and `else if` always start their own line after the closing brace; never `} else`.
- Function bodies reserve the brace line for a one-line comment on the body (`{   // counts a started attack as normal or counter, by who hit the unit last`), or the empty placeholder `{   //` when there is nothing to say, so a function is told apart from data at a glance. What the comment says is set out under Comments. The body starts on the next line, even when it is one expression.
- Data is Allman: struct and enum definitions and multi-line struct literals put `{` alone on its line and the fields start below it.
- A `match` arm with a block body opens run-in like any block; if one arm of a `match` needs braces, every arm of that `match` uses them. Single-expression arms without braces stay on one line (`Weapon::Melee => "melee",`) and may break after `=>` with the body indented two levels when long.

### Parentheses and spacing

- A condition that is an operator expression (comparison, arithmetic, `&&`, `||`) is wrapped with a space inside each parenthesis: `if ( maxAttacks <= attackCount )`, `else if ( player.LastInputMs == 0 )`, `while ( count < 60 )`. A bare name or a single call takes none: `if bCounter`, `if IsCounter(target, lastAttacker)`. `if let`, `while let` and `let ... else` cannot take them.
- The `for` iterable is wrapped the same way: `for frame in ( endFrame.saturating_sub(kHistoryFrames)..endFrame )`.
- Tuple values and tuple patterns are spaced inside: `( sum, count )`, `let ( weapon, target ): (Weapon, EntityId) =`, `for ( index, unit ) in ( ... )`. Tuple types are tight: `(u16, u16, Ms)`.
- In a pattern (match arm, `if let`, `let ... else`) a variant with a payload is spaced inside: `Ok( chosen )`, `Err( reason )`, `Any( value )`, `Any(( weapon, target ))`. Constructing a value is a call and stays tight: `Any(target)`, `Err(Reason::NoTarget)`, `EntityId(7)`, `Decision::Refused(reason)`.
- Call arguments and nested calls inside a condition stay tight: `( context.HitChance(weapon) < kCounterMinHitChance )`.
- Closures: a space after the opening parenthesis of the call, pipes tight to the parameter, the body always in braces: `.map( |queuedAttack| { queuedAttack.Weapon })`. A multi-line closure body opens Horstmann on the next line and ends on its tail expression; `return` is reserved for functions.

### `let` initialisers

- A one-line `if` on a `let` stays on the `let` line while it reads cleanly: `let action: Action = if ( weapon == Weapon::Melee ) { Action::Strike } else { Action::Shoot };`. When visibly long, the `=` ends the `let` line and the one-line `if` moves to the next line, indented one level.
- An `if` that produces several values, or any multi-line `if` or `match`, always breaks after the `=` with the expression on the next line indented one level and its blocks under it; the branches close on their value lines (`{   ( state.AttackCount, kMaxAttacks, state.LastAttackMs ) };`).
- `let ... else`: the `let` line ends after the scrutinee. When the else body is a path change (`continue`, `break`, a plain `return`) it is one indented line: `else { continue; };`. When it returns a value, `else`, `return` and the expression each start a line, indented one level each.

### Returns

- A one-line function body is the only place a tail expression (no semicolon) stands as the return value: `{   //` then `Decision { ... }` then `}`.
- Every longer function ends with an explicit `return ...;`. A returned `match` or `if` writes `return` alone on its line with the expression on the next line, indented, and `;` after its closing brace.
- The return fragment (the `let` that composes the return value, then the `return`) is separated from the last step by a blank line.

### Segmentation: blank lines mark the steps

A function body is a sequence of numbered steps. Each step starts with a one-line comment
(`// 3. a counterattack is thrown off balance, so it needs a likely hit`), and if one step in a
function has a comment every step does, so a reader knows where each step ends. Rules:

- one blank line between steps, never two, and none before the closing brace; a blank line separates the brace-line comment from the first step when the steps are commented;
- a step is the `let`s that feed one result plus the check or use of that result, so a gate (`if ... { return ...; }`) sits at the end of the step it tests; a step may hold several fragments separated by blank lines, and the step, not the fragment, gets the comment;
- an early return is never nested inside a `let` initialiser's branches; the `let ... else` and `Err( reason ) => return` shapes above are the two sanctioned forms. Where control flow leaves no other choice, the return line itself carries the comment: `return; // early out: <why>`;
- when a step grows past about twelve lines it becomes a named helper and the step keeps its comment and calls it (the world's `Tick` is a list of such steps);
- struct definitions with more than about eight fields are grouped the same way: a blank line and a comment head each group (`// normal attacks`, `// counterattacks`).

What the `///` block, the brace-line comment and a step comment each say is set out under Comments.
`//!` is only legal at the top of a file or module.

### Width

About 80 columns from the first non-space character is the comfortable width. It is an aesthetic
rule, not a page width: indentation does not count, a long line is a smell to notice when writing
or reviewing, not an error to fix, and nothing is wrapped to satisfy a number.

## Comments

A comment says what the code cannot say for itself: a reason, a constraint, a fact from outside the
code, or a quick orientation for the reader. The code is the only home of the logic. A comment a
reader could recover from the code in a minute is deleted.

Comments are read by people and by language models. A model takes a comment as true, and takes one
phrased as work as a task, so a wrong comment costs more than a missing one.

### What each comment is for

- **`//!` at the top of a file** says what the module is for and where it sits; for a module that implements a rule or an algorithm, the idea behind it and when it applies. It may name the module's parts or modes in loose terms. It carries no values and does not walk through a function's checks: those are read in the function.
- **`///` above a signature** faces the caller: what the function promises and what it needs. It does not walk through the body. It may state a decision the body makes when a reader would want to know it before reading the code; a reason is added when the decision would otherwise look like a mistake.
- **A field** is commented only when a reader would use it wrongly without the note; Fields below has the rule. **The comment on a `k` constant** says why the value is what it is, when there is a reason to give.
- **The brace-line comment** faces the reader of the body: the gist in one plain sentence, at the precision you would say it aloud. When the `///` already reads at a glance, the brace-line does not repeat it; it carries the fact that explains the body, or stays `{   //`.
- **A step comment** is a heading in domain terms for what the step establishes (`// 3. a counterattack is thrown off balance, so it needs a likely hit`), not the condition operand by operand.

When a `///` is long enough to need a gist below it, and when a decision needs its reason, are
judgement calls.

```rust
/// The enemy this unit attacks next, or `None` when no enemy qualifies now. The target is
/// the qualifying enemy this unit has hit the fewest times, the nearer one on a tie. Range
/// is measured from where the unit will stand when the swing lands, not from where it
/// stands now, so a charging unit still reaches a target it is closing on.
fn PickTarget(enemies: &[EnemyView], tuning: &Tuning, unit: &Unit) -> Option<EntityId>
{   // picks the least-hit enemy that the unit can still reach

/// Whether the unit has the resource that attacking with `weapon` needs.
fn CanPay(unit: &UnitView, weapon: Weapon) -> bool
{   // Melee spends stamina; Ranged spends ammo
```

### Fields

The name and the type say what a field is. When a name needs a sentence to explain it, the first
fix is the name. A field gets a comment only when a reader would use it wrongly without one: a
sentinel value, an index convention, a range, when the value is reset. The unit never needs a note,
because its suffix is in the name. The form of the comment says how much it matters:

- **no comment** when the name and type say enough, which is most fields;
- **a short note on the same line** for one small fact the name cannot carry (`pub LastAttackMs: Ms,   // 0 = never`). It is a plain `//`, never `///`: Rust attaches a `///` to the item after it, so on the same line it would document the next field. Notes align in a column within a group;
- **a `///` block above** for a field that is easy to misuse and needs more than a few words. A blank line stands before the block, so it is not read as part of the field above.

A note that does not fit on the line within the comfortable width means the field wants a better
name or a `///`. A `//` line on its own inside a struct is a group heading, not a note on the field
below it. Configuration fields follow the same rule: they are also keys in the config file, so
where a rename costs too much a same-line note stands in for it. The same sentence never stands on
a field and on its `k` constant.

### What no comment carries

- **A number copied from the code.** The value is in the code; the comment gives its reason and uses the name. Not `/// ...so a path older than 500 ms is no longer safe to follow.` but `/// Enemies move fast, so an older path is no longer safe to follow.` Example values (`(e.g. 0.01)`) and another module's values count as copies.
- **A condition restated.** `// if grounded and not stunned` above `if ( bGrounded && !bStunned )` adds nothing: name the situation or give the reason.
- **History.** No `since <date> (was X)`, `legacy` or `used to`: that belongs in the commit message. A reason says why the code is right as it stands, and stays. Not `// since 2025-03-05 (was 0.80): no cap, the top of the difficulty scale` but `// no cap: the top of the difficulty scale`. Evidence behind a value carries its date.
- **A pointer outside the code.** No ticket ids, no references to a design spec or plan (no `(spec 9.5)`, no step numbers from it) and no file paths: a reader follows them at a cost or cannot follow them at all, and they go stale when the target moves. Another item is named in backticks by its Rust name or module path (`combat::damage::falloff`), the one name a rename already searches for.
- **Work or instructions.** No `TODO` or `FIXME`: deferred work goes in the tracker. No policy text: rules live in this file. A known limitation is stated as a fact (`does not handle a unit that dies mid-swing`).
- **A fact stated twice.** A rule is explained once, where it is defined. Every other place uses the name.

### Test comments are the exception

Inside a test, a comment may carry the test's own numbers and the arithmetic that leads to the
expected value, because test code is hard to read without it. The comment explains why the outcome
is expected, not what the assertion checks.

### Keeping comments true

A change re-reads every comment in the function it touches, and the module header when the change
alters what the module does, and corrects the ones it made false. A comment that disagrees with its
code is reported; it is not resolved by quietly editing either one.

## Files: a module with children is a sibling file, not `mod.rs`

A module that has child files is declared in `name.rs` next to the `name/` directory that holds
the children (`combat.rs` + `combat/damage.rs`), never in `name/mod.rs`. The file name then
says which module it is in every editor tab and search result.

rustfmt cannot produce this layout, so `rustfmt.toml` disables formatting for the workspace; the
compiler and `cargo clippy` remain the automatic checks. Every crate root allows the lints these
conventions trip (`non_snake_case`, `non_upper_case_globals`, `unused_parens`,
`clippy::needless_return`, `clippy::manual_range_contains`) and nothing else.

## Tests

Keep the checked-in test suite as small as possible so gameplay rules, configs and wiring can
change freely without maintaining test harnesses.

- **Throwaway tests are fine**: write temporary tests freely to check a change or reproduce a bug,
  then delete them before committing.
- **Permanent tests require high bar**: only check in tests that guard high-cost, low-churn
  invariants — the safety of actions that cannot be undone (a save file written once and whole,
  recovery after a crash, nothing granted twice), pure math or wire/JSON parsing correctness,
  shipped config parse smoke checks, or zero-allocation hot-path contracts.
- **Avoid checking in brittle mirrors**: do not add unit tests for fast-changing gameplay rules or
  balance values, exact log/UI formatting strings, per-field config defaults, heavy mock harnesses,
  or scripted golden replays.
- **Fast-forward time, never real time**: any test (checked-in or throwaway) that simulates a
  round, timer, pause, cooldown, or timeout must run in fast-forward using synthetic timestamps or
  a manually advanced clock — never `thread::sleep` or real wall-clock waits.
