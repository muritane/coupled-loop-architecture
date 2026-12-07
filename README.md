# Coupled Loop Architecture

**Multi-timescale networks of viability-preserving, capability-generating feedback processes.**

An independent research platform: the organization of interacting processes is the subject, not cultivation, growth, optimization or preservation as universal objectives.

## Research question

How do feedback processes, operating at different timescales under finite resources, interact, regulate, regenerate, compose and reorganize themselves so that jointly realizable capabilities emerge and remain accessible?

Components implement local mechanisms. Loops organize interactions across components; loops can themselves participate in higher-order relations. Shared code is distinct from shared runtime resources. Joint viability requires compatible timing, resources, observations, authority and effects. Opportunity windows can be generated, not merely detected.

See [foundations](docs/foundations.md) for the architecture, [loop organization](docs/loop-organization.md) for heterogeneous interacting loops and their management, [human–phone–environment](docs/human-phone-environment.md) for the proposed next research environment, [infrastructure experiment](docs/experiment.md) for the existing executable regression case, and [research directions](docs/research.md) for falsifiable extensions.

## Research focus

The primary question is not thermal regulation or the optimization of a single participant. It is how many heterogeneous feedback processes can form coherent, temporarily coupled, mutually supporting systems without requiring every process to understand or control the whole. A human, a phone and a changing environment provide a richer prospective testbed for sensing, modeling, action, communication, recovery, delegation and capability generation. The human and phone are distinct participants with partial observations, different timescales and complementary capabilities; neither is assumed to be a universal controller.

Heat is one instance of a quantity whose evolution changes the conditions for other processes. The existing infrastructure experiment is retained as a bounded regression case, not the organizing theme of the project. The next implementation should make loops and their interactions first-class and support observable changes to their organization. The human–phone scenario and generalized loop runtime are currently specifications, not implemented features.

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
