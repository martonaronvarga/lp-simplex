# lp-simplex

A small Rust implementation of the two-phase primal simplex algorithm. It
maximizes **cᵀx** subject to **Ax = b** and **x ≥ 0**, using arbitrary-precision
rational arithmetic. For a constraint such as `2x + y ≤ 6`, include a
nonnegative slack variable and write `2x + y + s = 6` with objective
coefficient zero for `s`.

## Run the solver

Use Rust and Cargo, or run `nix develop` to enter the project's pinned
development shell. Run the bundled example or pass the path to an LP file.

```sh
cargo run --release
cargo run --release -- examples/klee_minty_hard.lp
```

With no arguments the solver uses [examples/42.lp](examples/42.lp) and prints

```text
Optimal solution
Objective: 42
Primal: [4, 6]
Dual: [3, 5/2]
```

The primal vector follows the input variable order. The dual vector has one
entry per original constraint, including redundant rows. For an unbounded
problem, the solver prints a nonnegative direction `d` with `Ad = 0` and
`cᵀd > 0`. It prints `Infeasible` if no feasible point exists.

## Input format

1. The first line contains the number of variables `n`.
2. The second line contains the number of constraints `m`.
3. The next line contains the `n` objective coefficients.
4. Each of the next `m` lines contains `n` coefficients followed by the right-hand side.

Separate entries with whitespace. Use integers or fractions such as `-3/2`.
The bundled example maximizes `3x₁ + 5x₂` with `x₁ = 4` and `2x₂ = 12`.

```text
2
2
3 5
1 0 4
0 2 12
```

## Development

```sh
cargo test --locked
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo bench --locked --bench solve
```

The benchmark reports the median time per solve across seven batches.
It parses each problem once and checks its optimum before timing.
See [the algorithm overview](OVERVIEW.md) for the tableau layout and pivot rules.
