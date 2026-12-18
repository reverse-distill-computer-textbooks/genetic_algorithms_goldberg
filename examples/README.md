# Exact deception lab

From the repository root:

```sh
python3 examples/python/deception.py
rustc --edition=2021 -D warnings examples/rust/deception.rs -o /tmp/gold-deception
/tmp/gold-deception
```

The tests exhaust every two-bit table with entries from 0 to 7. Schema means from direct enumeration and from Walsh sums must agree exactly after removing denominators. In the separate three-bit example, the marginal-choice string is 000 at fitness 8, but the maximum is 111 at fitness 10. This diagnostic is exact for the finite tables only. It does not test GA convergence or predict run time on a larger landscape.
