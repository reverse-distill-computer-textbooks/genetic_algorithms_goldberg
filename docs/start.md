# Start here

An independent companion to David E. Goldberg’s 1989 book. Keep three separate objects in mind: the objective you care about, the fitness that allocates search effort, and the encoding that determines which changes are cheap.

![One generation of search](../diagrams/search.svg)

## Reading path

Start with the [population loop](01.md). Read [the mathematics](02.md) before interpreting a successful run, and [the representation chapter](03.md) before choosing how to round or repair a candidate. The book then moves to [operator design](05.md) and [learning with rule populations](06.md).

## Deception lab

When marginal fitness points one way, a better joint setting may point the other. This lab uses exact integer Walsh numerators and independently computed schema averages. Its deliberately deceptive three-bit table illustrates an interaction; it does not establish the success rate of any population search.

- [Python lab](../examples/python/deception.py)
- [Rust lab](../examples/rust/deception.rs)
- [Run and interpret the lab](../examples/README.md)
