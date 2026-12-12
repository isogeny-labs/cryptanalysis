"""Compute quotient characteristic polynomials from exact matrix powers."""

import hashlib
import json
import subprocess
import tempfile
from pathlib import Path


def matrices():
    """Expose the graph verifier's rows in a temporary build, before its checks."""
    source = Path(__file__).with_name("weighted_quotient.rs").read_text()
    anchor = "    assert_eq!(clusters, fibers.into_values().collect::<BTreeSet<_>>());"
    if source.count(anchor) != 1:
        raise ValueError("expected one matrix extraction site")
    emit = """
    let rows: Vec<Vec<_>> = matrix.values().map(|row|
        matrix.keys().map(|&j| row[j]).collect()).collect();
    println!("DATA [{q},{d},{g},{rows:?}]");
"""
    with tempfile.TemporaryDirectory() as tmp:
        src = Path(tmp) / "export.rs"
        src.write_text(source.replace(anchor, emit + anchor))
        exe = Path(tmp) / "export"
        subprocess.run(
            ["rustc", "--edition", "2021", "-O", "-C", "overflow-checks=yes",
             "-D", "warnings", str(src), "-o", str(exe)], check=True
        )
        output = subprocess.check_output([str(exe)], text=True)
    for line in output.splitlines():
        if line.startswith("DATA "):
            yield json.loads(line[5:])


def divide(a, b):
    quotient, rem = divmod(a, b)
    if rem:
        raise ArithmeticError("inexact division")
    return quotient


def traces(matrix):
    """Find the first dependence of I,A,... by integer row operations.

    Every elimination step also updates a polynomial encoding the same
    linear combination of powers. A zero residual certifies a recurrence
    for all later traces, without supplying any eigenvalue or degree.
    """
    n = len(matrix)
    sparse = [[(j, x) for j, x in enumerate(row) if x] for row in matrix]
    power = [[int(i == j) for j in range(n)] for i in range(n)]
    basis = []
    values = []
    for degree in range(n + 1):
        values.append(sum(row[i] for i, row in enumerate(power)))
        residual = [x for row in power for x in row]
        coeff = [0] * degree + [1]
        for pivot, row, poly in basis:
            a, b = row[pivot], residual[pivot]
            if b:
                residual = [a*x - b*y for x, y in zip(residual, row, strict=True)]
                coeff = [a*x for x in coeff]
                for j, y in enumerate(poly):
                    coeff[j] -= b*y
        pivot = next((i for i, x in enumerate(residual) if x), None)
        if pivot is None:
            for t in range(degree + 1, n + 1):
                total = sum(c * values[t-degree+j] for j, c in enumerate(coeff[:-1]))
                values.append(divide(-total, coeff[-1]))
            return values
        basis.append((pivot, residual, coeff))
        result = [[0] * n for _ in range(n)]
        for out, neighbors in zip(result, sparse, strict=True):
            for j, weight in neighbors:
                for k, entry in enumerate(power[j]):
                    out[k] += weight * entry
        power = result
    raise ArithmeticError("Cayley-Hamilton bound exceeded")


def characteristic(matrix):
    """Use Newton identities to recover all coefficients in descending order."""
    sums = traces(matrix)
    coeff = [1]
    for i in range(1, len(sums)):
        coeff.append(divide(-sum(c*sums[i-j] for j, c in enumerate(coeff)), i))
    return coeff


def verify(order, d, g, matrix):
    actual = characteristic(matrix)
    size = len(matrix)
    determinant = (-1)**size * actual[-1]
    n = order - 1
    q = divide(n, d*g)
    r = 3*(q-1)
    s = size-1-r
    k = 3*(n-1)
    if size != g*q*q or s < 0:
        raise ValueError("inconsistent block parameters")
    expected = [1]
    for root in [k] + [n-3]*r + [-3]*s:
        expected = [a - root*b for a, b in zip(expected+[0], [0]+expected, strict=True)]
    if actual != expected or determinant != k*(n-3)**r*(-3)**s or determinant <= 0:
        raise ArithmeticError((order, d, g, size))
    digest = hashlib.sha256(json.dumps(actual, separators=(",", ":")).encode()).hexdigest()
    print(f"Q={order} d={d} g={g} N={size} det={determinant} sha256={digest}")
    return len(actual)


if __name__ == "__main__":
    counts = [verify(*record) for record in matrices()]
    if len(counts) != 116:
        raise ValueError("unexpected matrix count")
    print(f"matrices={len(counts)} coefficients={sum(counts)} positive={len(counts)}")
