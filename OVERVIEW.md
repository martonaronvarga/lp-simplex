# Solver overview

`parse_lp` reads a maximization problem in equality form. `SimplexSolver::solve`
constructs a fresh tableau for each call and returns a `Solution`. All entries
are exact `BigRational` values.

## Phase I

The solver negates rows with negative right-hand sides. If the columns
already include a full identity basis, the right-hand side gives a feasible
basic solution. Otherwise the solver inserts an identity block of artificial
variables and maximizes the negative of their sum.

A nonzero optimum means the original problem is infeasible. At zero, a
basic artificial variable can leave through any nonzero original coefficient
in its row. If there is no such coefficient, the row is redundant.

## Pivoting

Both phases store the right-hand side in the last column and the objective in
the last row. The objective starts at `(-c, 0)`. Eliminating the basic columns
puts the current objective value in the bottom-right corner.

Bland's rule selects the first column with a negative objective-row entry.
Among rows with a positive entry in that column, the solver minimizes the
ratio of the right-hand side to the column entry. The smallest basic variable
index breaks ties. A pivot divides the leaving row by the pivot element, then
eliminates that column from every other row, including the objective.

## Phase II

After Phase I, the transformed identity block records how the remaining rows
depend on the original constraints. The solver corrects the signs of flipped
rows, restores the original objective, and applies the same row operations
to the tableau and this block. Its objective row gives the dual multipliers
in the original constraint order, even after redundant rows have been removed.

When no improving column remains, the basic variables take the right-hand
side values and the other variables are zero. If an improving column has no
leaving row, increasing its variable by one and adjusting the basic variables
by the negative of that column gives an improving feasible direction.
