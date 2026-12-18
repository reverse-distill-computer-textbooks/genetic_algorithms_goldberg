# Appendix E · Analyzing bit encodings through fitness partitions

## Decompose the objective
On a uniform bit cube, express the objective as a weighted sum of parity signs over bit subsets. The coefficient for a subset is the mean of the objective times that subset's sign, because distinct parity signs are orthogonal under the uniform measure.

## Work a two-bit example
For scores at `00,01,10,11` of 2, 0, 0, 4, the constant term is 1.5, the two singleton coefficients are −0.5 each and the pair coefficient is 1.5. Reconstruct `01` as 1.5 − 0.5 + 0.5 − 1.5 = 0. The example uses the convention that a zero bit has sign +1.

## Read what is retained by a schema
Averaging over free bits cancels every parity term that contains one of those bits. Pinning only the first bit retains the constant and first singleton coefficient, not the pair interaction.

## Spot misleading marginal averages
Assign scores 8, 0, 0, 9. This has a strong interaction but both marginals favor the global optimum. Change the scores to 8, 7, 0, 9 and now fixing the first bit to zero has mean 7.5 versus 4.5 for one, even though `11` is best. Diagnose the misleading partition separately from whether an actual optimizer stalls.

## Construct a stress test deliberately
A block that misleads both two-bit singleton preferences cannot have 11 as its strict optimum, since the two inequalities would imply that 00 outscores 11. To mislead all singleton preferences, use three bits: score 4 at 000, 3 at weight one, 2 at weight two and 5 at 111. Each zero-bit partition has mean 3 and each one-bit partition also has mean 3; increasing 000 to 4.5 yields a strict pull toward zero while leaving 111 optimal.

## Takeaway
Coefficients describe the objective under a chosen coding and weighting. Predicting population behavior also requires knowing selection, linkage and how the population samples that coding.

## Original check
**Q: Will a pair coefficient contribute when one of its bits is free?** Not under uniform averaging over the free bit. The positive and negative occurrences cancel.

## Original coding exercise
Enumerate the eight scores of the strict three-bit block, compute the eight parity coefficients directly, and reconstruct every score. Compare the exact best genotype with the one predicted by the three singleton marginals.
