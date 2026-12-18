# Appendix B · Porting old examples to a reproducible lab

## Start with a tiny executable
Have it print one seed and one fixed population length. Confirm that a clean checkout produces the same output, before introducing randomness or file formats.

## Separate calculation from input and output
Write scoring and mutation as functions that accept explicit arguments. Put printing in the command-line entry point so tests can import or call the mechanics without parsing a report.

## Drive a useful calculation
Select one of three colors using integer weights and test exact interval boundaries with injected tickets. A test of the mapping is not a test of the pseudorandom generator.

## Plan the transition to repeated runs
Record seed, generator variant, population size and evaluation budget. When sharing fixtures across Python and Rust, use the same integer widths and overflow rules rather than relying on the languages' default random libraries.

## Takeaway
Separate source-era syntax from scientific behavior. Reproducibility depends more on explicit inputs and state than on translating statements one by one.

**Q: Why not test randomness by expecting equal counts in a small run?** A fair generator need not balance a small sample. Verify deterministic mapping first; assess distributional properties separately with an appropriate sample and test.
