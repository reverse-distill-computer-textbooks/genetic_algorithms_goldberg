# Appendix D · A small classifier-system implementation blueprint

Use records with a condition, a message to emit, a strength and an identifier. Separate the detector's input tokens from the queue of internal messages. Specify whether newly emitted messages are matched immediately or only on the next tick. Break bid ties deterministically in replay tests. For ongoing credit, store the actual producer of a token, not merely all rules that could have produced it.

Original fixture: an input `warm` makes rule A emit `inspect`; rule B consumes that message and emits `log`. Schedule an unrelated token at the same time and verify that its producer does not get credit merely for appearing in the trace.

**Q: Why test the message scheduler before turning on evolutionary replacement?** Otherwise a timing bug can change behavior and fitness together, hiding that the learned policy is compensating for a scheduler error.
