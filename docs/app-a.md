# Appendix A · Counting and uncertainty toolkit

## Count by stages
For a green or blue body and three distinct displays, the product rule gives six ordered configurations. If one display is incompatible with green, count the branches separately: two plus three.

## Order matters
Selecting two distinct job labels from four for first and second yields 12 ordered arrangements. Swapping the labels changes the schedule.

## Order does not matter
Selecting an unordered two-job batch from four yields six: every unordered pair appeared twice in the schedule count.

## Expand by the number of choices
In $(a+b)^4$ the coefficient of $a^2b^2$ is six, the number of choices of which two factors contribute $b$.

## Specify outcomes before events
For four bits, a sample point is a whole bit vector; “even parity” is an event containing eight such points.

## Probability consistency
Disjoint events add; overlapping events require subtracting the intersection. A complement has mass one minus the event's mass.

## Uniformity is an assumption
Eight even vectors out of 16 imply probability one half only under uniform draws. Biased independent bits generally break that symmetry.

## Update a denominator
Under fair bits, knowing the first two are zero leaves four equally likely suffixes. The all-zero vector now has probability one quarter, not one sixteenth.

## Split by mutually exclusive causes
For two proposal operators, split the overall improvement rate into the two operator-specific rates weighted by how often each operator runs.

## Infer a cause from an observation
Suppose proposal operators run equally often and improve with probabilities 0.1 and 0.3. An improved proposal came from the second with probability 0.3/(0.1+0.3), or 0.75.

## Independence is not exclusivity
Two draws with replacement from a fixed distribution can be independent. First- and second-parent draws conditioned on picking distinct indices generally are not.

## One trial versus the count
An improvement indicator can be Bernoulli. Its sum over 12 independent, equal-rate trials is binomial. Adaptive proposal selection can violate both trial assumptions for that sum.

## Average a cost
A check taking one tick 90% of the time and 11 ticks otherwise has expectation two ticks, but a hard two-tick deadline still fails on one tenth of checks.

## Interpret limits carefully
The law of large numbers explains stabilization of sample averages under its assumptions; a central limit approximation describes scaled fluctuations under separate conditions. Neither makes correlated individuals within one generation equivalent to independent seeded runs.

## Takeaway
Write down the unit sampled, the distribution and the conditioning before deriving counts or uncertainty.

## Original check
**Q: Can you use a binomial interval for the successes from 100 offspring in a shared adaptive population?** Not on that count alone. Run independent populations and define success at the level of the run.
