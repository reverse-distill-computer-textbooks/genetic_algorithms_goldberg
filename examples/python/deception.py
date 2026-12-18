"""Two-bit search: compare a weak marginal signal to the joint optimum."""
from itertools import product


def sign(mask, word):
    return (-1) ** ((mask & word).bit_count() % 2)


def spectrum(table):
    """Return integer numerators; every coefficient has denominator four."""
    return [sum(f * sign(m, x) for x, f in enumerate(table)) for m in range(4)]


def validate(table):
    w = spectrum(table)
    for x, f in enumerate(table):
        assert sum(c * sign(m, x) for m, c in enumerate(w)) == 4 * f
    checks = 0
    for fixed in range(4):
        for pattern in range(4):
            if pattern & ~fixed:
                continue
            direct = [f for x, f in enumerate(table) if x & fixed == pattern]
            numerator = sum(w[m] * sign(m, pattern) for m in range(4) if m & ~fixed == 0)
            assert len(direct) == 1 << (2 - fixed.bit_count())
            assert numerator * len(direct) == 4 * sum(direct)
            checks += 1
    return checks


def main():
    cases = sum(validate(t) for t in product(range(8), repeat=4))
    deceptive = [8, 5, 5, 0, 5, 0, 0, 10]
    w = [sum(f * sign(m, x) for x, f in enumerate(deceptive)) for m in range(8)]
    assert all(w[m] > 0 for m in (1, 2, 4))
    # Positive first-order coefficient favors zero under this sign convention.
    assert max(range(8), key=deceptive.__getitem__) == 7
    print(f"schema checks: {cases}; reconstruction checks: {8**4 * 4}")
    print(f"Walsh numerators: {w}; denominator: 8")
    print("marginal choice: 000 (fitness 8); joint optimum: 111 (fitness 10)")


if __name__ == "__main__":
    main()
