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

## Concept and Background

Every style guide is a trade-off. We write coding standards because we want code that is easy to read and maintain, but someone has to type it, and most engineers are lazy: we'd rather write whatever is fastest. So a style guide could only ask for as much readability as people would put up with writing. Now I can create standards that are impossibly annoying to write, and the AI won't care. This guide is my toy experiment in that direction: optimize for readability and comprehension, with no compromise.

Most of these rules have a story behind them. Either something I picked up along the way, or just the prettiest way that made the most sense to me.

The concept of overly verbose function names are from the wisdom of a great engineer and mentor I worked under at Disney Interactive. He felt that the less you want someone changing your function, or the more complicated it is, the longer its name should be  (and ironically, he had terrible spelling). The idea was, anyone who uses it or changes it then does so with eyes wide open. 

Around this time I also started reading about different indentation styles, and found that through high school and college I was very much a K & R style indenter. After I got into the industry and had to work more with other people, Allman necessarily was my default. But I read about Horstmann indenation which seemed like a lovely middle ground between the two. I've always been curious what a large project would look like indented with Horstmann, but auto-formatting tools generally don't support it. So here we are, technology has caught up and Horstmann style is possible!

When I began work at Infinity Ward I remember how irritating the style guide initially was, it called for of extra spaces inside parenthesis and around operators, creating tons of extra padding. It took a little bit of time on Call of Duty to build the habit, but now it's been nearly 15 years and I still can't break the habit. I must admit after I got past the frustration of hitting the spacebar so much more, it does make the code easier to read.

The `k` on constants comes from my time on Natural Selection 2, where every tuning and balance variable started with `k`. 
In many styles, `k` prefixed variables are meant to indicate constant variables. But in games, we generally want our design values to be editable on the fly, even if they are conceptually "constants". So, here, `k` doesn't mean code constant - it means an "unchanging" tuning or balance value.

I don't remember when I started banning greater-than operators in my code, but I remember why. Whenever I was skimming code and hit a comparison, I had to do mental gymnastics to work out which direction it went, flipping the sides in my head. Smaller on the left always made more sense to me, and I've found it to be a much faster read when every comparison goes the same direction. The ban also keeps `>` comparators from being confused with `->` and `=>` operators, a nice bonus.

Many of the smaller idioms are just things I invented along the way, because I felt they made the code easier and quicker for me to read; or decisions I made to try to smooth out the idiosycrantic style of standard Rust code which was making it hard for me to follow despite all my experience with other languages.

None of these rules are the fastest way to write code. Each one earned its place by making code easier to read, and with an AI doing the typing, that is the only test left.

## License

[MIT](LICENSE). Copy it, change it, and use it in your own projects.
