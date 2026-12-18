# Appendix C · A minimal genetic-search implementation blueprint

Represent the generation as a vector of immutable bit strings and their objective values. Build the next vector separately. Draw parents from weights computed from the old vector, apply crossover to copies, then mutate and score offspring. Stop at an evaluation budget, not on silently repeated generations. Keep the best ever separately from the best current if you want to report both.

Original fixture: three individuals have fitness 1, 3 and 0. With integer tickets 0 through 3, select the first for ticket 0 and the second otherwise. The third gets no ticket; for all-zero weights, choose a documented fallback such as uniform sampling. A test should check both the degenerate case and the last boundary.

**Q: What goes wrong if newborns are written into the parent vector?** Later selections can see a mixture of old and new candidates. That is a different replacement policy, not a harmless storage optimization.
