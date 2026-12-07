# Coupled Loop Architecture

**Multi-timescale networks of viability-preserving, capability-generating feedback processes.**

An independent research platform: the organization of interacting processes is the subject, not cultivation, growth, optimization or preservation as universal objectives.

## Research question

How do feedback processes, operating at different timescales under finite resources, interact, regulate, regenerate, compose and reorganize themselves so that jointly realizable capabilities emerge and remain accessible?

Components implement local mechanisms. Loops organize interactions across components; loops can themselves participate in higher-order relations. Shared code is distinct from shared runtime resources. Joint viability requires compatible timing, resources, observations, authority and effects. Opportunity windows can be generated, not merely detected.

See [foundations](docs/foundations.md) for the architecture, [experiment protocol](docs/experiment.md) for the executable scenario, and [research directions](docs/research.md) for falsifiable extensions.

## Run

Stable Rust, no third-party dependencies.

```sh
cargo test --all-targets
cargo run --release -- coordinated
cargo run --release -- local
cargo run --release -- aggressive
cargo run --release -- coordinated --trace > trace.csv
```

The initial scenario couples workload deadlines, shared power, thermal regulation, delayed sensing, backup preparation, routing and maintenance. All strategies use identical physical resources and demand. CSV traces expose actual timing and margins, suitable for timeline visualization.

This is an illustrative deterministic simulation, not a physical datacenter model, a general hypergraph runtime or autonomous architecture discovery. Negative results matter. See the existing [CC BY 4.0 license](LICENSE), which remains unchanged.

## Related work

[Coupled Viability](https://github.com/muritane/coupled-viability), [Adaptive Capability Architecture](https://github.com/muritane/adaptive-capability-architecture), [Diagnostic Resolution](https://github.com/muritane/diagnostic-resolution), [Constraint Architecture](https://github.com/muritane/constraint_architecture), [Tank Rust](https://github.com/muritane/tank-rust), [Organizational Persistence](https://github.com/muritane/organizational-persistence), and [de-law-rs](https://github.com/muritane/de_law_rs) provide precedents, not dependencies or superseded projects.
