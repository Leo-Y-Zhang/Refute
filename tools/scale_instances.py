#!/usr/bin/env python3
"""Writes the unsatisfiable formulas the solver gate measures speed on.

Usage: scale_instances.py DIR

Three families, because the cost of checking a proof has two parts and no one
family shows both:

  vdw_3_K     the van der Waerden formula on 1..n, n = W(3, K): two colours, no
              three evenly spaced numbers of the first, no K of the second.
              Hardly a unit clause in the proof, so all of the time goes on
              walking watch lists.
  random_V    random 3-SAT above the threshold, for the same reason.
  prime_P     a multiplier circuit whose output is wired to a prime and whose
              two inputs are not 1. Fixing the output makes units, and the
              solver learns more of them as it goes: this is the shape of the
              formulas that come from hardware and software checking.
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from instances import random_3sat, write_cnf  # noqa: E402


def van_der_waerden(first, second, n):
    """Number i is variable i, true for the second colour."""
    clauses = []
    for length, sign in ((first, 1), (second, -1)):
        for start in range(1, n + 1):
            for step in range(1, (n - start) // (length - 1) + 1):
                clauses.append([sign * (start + step * at) for at in range(length)])
    return n, clauses


def prime(value, bits):
    """`a * b = value` with `a` and `b` of `bits` bits, neither of them 1."""
    clauses = []
    count = 2 * bits

    def fresh():
        nonlocal count
        count += 1
        return count

    def gate(inputs, truth):
        """A new variable equal to `truth` of the inputs, as clauses."""
        out = fresh()
        for row in range(1 << len(inputs)):
            values = [row >> at & 1 for at in range(len(inputs))]
            clause = [-lit if on else lit for lit, on in zip(inputs, values)]
            clauses.append(clause + [out if truth(values) else -out])
        return out

    columns = [[] for _ in range(2 * bits + 1)]
    for i in range(bits):
        for j in range(bits):
            columns[i + j].append(gate([1 + i, 1 + bits + j], all))
    for at, column in enumerate(columns):
        while len(column) > 1:
            taken = [column.pop(0) for _ in range(min(3, len(column)))]
            column.append(gate(taken, lambda values: sum(values) % 2 == 1))
            if at + 1 < len(columns):
                columns[at + 1].append(gate(taken, lambda values: sum(values) > 1))
        for lit in column:
            clauses.append([lit if value >> at & 1 else -lit])
    for low in (1, 1 + bits):
        clauses.append([low + at for at in range(1, bits)])
    return count, clauses


FORMULAS = {
    "vdw_3_9": lambda: van_der_waerden(3, 9, 77),
    "vdw_3_10": lambda: van_der_waerden(3, 10, 97),
    "vdw_3_11": lambda: van_der_waerden(3, 11, 114),
    "random_200": lambda: random_3sat(200, 920, 11),
    "prime_1048573": lambda: prime(1048573, 20),
    "prime_16777213": lambda: prime(16777213, 24),
}

if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    os.makedirs(sys.argv[1], exist_ok=True)
    for name, build in FORMULAS.items():
        write_cnf(os.path.join(sys.argv[1], name + ".cnf"), *build())
