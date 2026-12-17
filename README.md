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

## Influences

Where the rules came from:

- **Spaces inside parentheses:** from Infinity Ward's style guide for working on Call of Duty's engine. It is a habit I have been unable to break in nearly 15 years.
- **Long function names:** from a great engineer at Disney Interactive, who suggested that the less you want someone changing a function, or the more complicated it is, the longer its name should be. Anyone who uses or changes it then does so with eyes wide open. Making a name more annoying to type is a great strategy for protecting complexity.
- **Horstmann braces:** in high school and college I indented K&R. Once I got into the industry and worked more with other people, Allman became my default. I have always been curious what a large project would look like in Horstmann, but no auto-formatting tool really supports it.
- **The `k` prefix:** from Natural Selection 2, where every tuning and balance variable started with `k`.
- **No greater-than:** reading a comparison used to take mental gymnastics, because I had to flip the sides in my head. Comparisons read much faster when they always point the same way. The ban also keeps `>` comparators from being confused with `->` and `=>` operators, a nice bonus.
- **The smaller idioms:** many of them are things I invented along the way, because they made the code easier and quicker for me to read.

Coding agents are what tied these together. They made me realize that the most important thing in a style guide is readability. I can make a style that is impossibly annoying to write, and the AI won't care. Engineering is all about tradeoffs, so a style guide can now be optimized for comprehension over ease of typing. The extra verbosity and structure also make the code more self-documenting, so my theory is that an AI has an easier time working in a codebase like this.
