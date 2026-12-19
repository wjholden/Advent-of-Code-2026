# Advent of Code 2026

Rust again!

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
12. `  `

# Lessons Learned
- `Vec::swap_remove` is a faster way to remove elements _if_ your application does not need to preserve element order.
- `rustfmt` on save in your IDE is great.
- `Vec::from_fn` stabilized just in time for this event.
- An _associated function_ is a function on a type that does not require any specific instance of that function (no `&self` in the parameter list), comparable to a static method in Java.
- Beware indented multi-line string literals - those spaces are part of the string!
- Switching from a recursive DFS with `HashSet` to an iterative BFS with a fixed-size array resulted in a 5x speedup. Use feature flag `-F day5-dfs` for comparison.
- `format!` ignores width parameters (i.e., `format!("{my_struct:5}")`) when your object calls its own `Display` implementation. An easy workaround is to build a string, such as `format!("{:5}", my_struct.to_string())`.
- `let Some(...) = ... else {}` is a nice idiom for guard clauses, avoiding unnecessary indentation.

# References
- https://asibahi.github.io/thoughts/a-gentle-introduction-to-z3/
