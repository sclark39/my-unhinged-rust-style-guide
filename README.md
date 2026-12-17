# My unhinged Rust style guide

A Rust style that deliberately departs from rustfmt and the standard naming conventions.
It is written for maintainers who know programming but may be learning Rust, so it favours readable
behaviour, explicit control flow and descriptive names over idiom and brevity.

```rust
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
```

## What's here

- [STYLE.md](STYLE.md): the rules, and the reasons behind many of them.
- [STYLE_SAMPLES.rs](STYLE_SAMPLES.rs): one sample per code shape, for reference. It is not meant to compile. Where the two disagree on layout, this file wins.

## Syntax and layout

- **Naming:** functions and fields are `CamelCase`, locals are `camelCase`, booleans are `bName` and tuning values are `kName`.
- **`Some` is spelled `Any`:** `if let Any( value ) = self.Get(frame)`.
- **Horstmann braces:** the opening brace gets its own line and shares it with the first statement. Data definitions use Allman braces instead.
- **Spaced conditions:** `if ( maxAttacks <= attackCount )`, but `if bCounter`.
- **No greater-than:** comparisons use only `<` and `<=`, so the smaller side is always on the left.
- **Explicit `return`:** every function longer than one line ends with one.
- **No rustfmt:** it can't produce this layout, so it is turned off.

## Names, comments and structure

These rules do not depend on the layout and apply to any Rust project:

- [Names](STYLE.md#a-names-length-follows-the-functions-weight) get longer as a function gets easier to misuse, and must stay true as the code changes.
- [Comments](STYLE.md#comments) say what the code can't: no copied numbers, history, ticket ids or `TODO`s.
- [Function bodies](STYLE.md#segmentation-blank-lines-mark-the-steps) read as a sequence of numbered steps.
- [Checked-in tests](STYLE.md#tests) are few, and guard things that are costly to break and rarely change.

## Using it

1. Copy `STYLE.md` and `STYLE_SAMPLES.rs` into your project, in the same directory.

2. Turn off formatting in `rustfmt.toml`:

   ```toml
   disable_all_formatting = true
   ```

3. Allow the lints the style trips, at the top of every crate root:

   ```rust
   #![allow(non_snake_case, non_upper_case_globals, unused_parens, clippy::needless_return, clippy::manual_range_contains)]
   ```

4. Add the `Any` alias to your core crate's `lib.rs`, then import it wherever you use it (`use crate::Any;`, or `use your_core_crate::Any;` from other crates):

   ```rust
   pub use std::option::Option::Some as Any;
   ```

If you work with a coding agent, point its instructions file at `STYLE.md` too.
