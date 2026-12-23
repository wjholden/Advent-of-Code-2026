# Advent of Code 2026

![TUI](TUI.png)

Rust again!

I mostly did these by hand this year. There were a few problems where I took some assistance from AI in debugging.
In 2026, I have generally found that [Gemini](https://google.com/ai) is excellent at spotting mistakes, optimization
opportunities, and minor design flaws in otherwise architecturally-sound codebases, but the model sent me down some
dead ends where my approach was doomed from the start. Sometimes the model was very helpful to not only locate the
error but to didactically point out the indicator leading to the root cause. Other times, the model was confidently
wrong about its approach even after a challenge. Maybe we've turned sychophancy down too much.

Advent of Code 2026 participation is [significantly down from last year](https://www.reddit.com/r/adventofcode/comments/1yjhy2g/2026_unofficial_aoc_2026_survey_results/).
I suspect that people no longer value coding skill anymore, as many models can now one-shot these problems.

# Daily Themes and Stars

1. `**` tally, refactoring
2. `**` arrays, cycles, modulo operations
3. `**` grids, geometry, rotations
4. `**` like dealing cards!
5. `**` DFS/BFS, test cases, positional numbers
6. `**` grids, inference, BFS, linear algebra (*very hard*)
7. `**` constraint solvers, inference, Gaussian Elimination (hard)
8. `**` PRNGs, inverse functions, triangular numbers
9. `**` grids, inference, circuits, connected paths, exponential-time complexity
10. `**` BFS, A*
11. `**` inverse functions, cannot brute force, ranges
12. `**` dynamic programming, recursion, pathfinding

# Lessons Learned
- `Vec::swap_remove` is a faster way to remove elements _if_ your application does not need to preserve element order.
- `rustfmt` on save in your IDE is great.
- `Vec::from_fn` stabilized just in time for this event.
- An _associated function_ is a function on a type that does not require any specific instance of that function (no `&self` in the parameter list), comparable to a static method in Java.
- Beware indented multi-line string literals - those spaces are part of the string!
- Switching from a recursive DFS with `HashSet` to an iterative BFS with a fixed-size array resulted in a 5x speedup. Use feature flag `-F day5-dfs` for comparison.
- `format!` ignores width parameters (i.e., `format!("{my_struct:5}")`) when your object calls its own `Display` implementation. An easy workaround is to build a string, such as `format!("{:5}", my_struct.to_string())`.
- `let Some(...) = ... else {}` is a nice idiom for guard clauses, avoiding unnecessary indentation.
- Cloning `self` to a mutable copy has been a source of annoying bugs for me. I forget to reference the name of the copy instead of `self`. Probably an [anti-pattern](https://rust-unofficial.github.io/patterns/anti_patterns/borrow_clone.html) anyways.
- `usize::wrapping_add_signed` with an array of constants `[(-1, 0), (1, 0), (0, -1), (0, 1)]` has become part of my standard approach to grid problems. Calls to `get` in [ndarray](https://docs.rs/ndarray/latest/ndarray/struct.ArrayBase.html#method.get), [nalgebra](https://docs.rs/nalgebra/latest/nalgebra/base/struct.Matrix.html#method.get), and [HashMap](https://doc.rust-lang.org/std/collections/struct.HashMap.html#method.get) all return `Option` values. The `None` value expresses that you have exited the boundaries of the grid.
- Day 12 was one of those problems where you definitely need to look at the input before searching for a general solution.

# References
- https://asibahi.github.io/thoughts/a-gentle-introduction-to-z3/
