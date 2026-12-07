# Foundations

## Organization rather than a universal action

Learning, forgetting, maintaining, repairing, exploring, committing, reducing, accelerating and reorganizing are possible processes. None is automatically the objective. Their relevance derives from the system, environment, purposes and consequences at a declared horizon. Continued existence is not by itself a normative justification.

## Three coupled structures

1. Component graph: implemented participants, ports, local state, typed interactions and physical/resource dependencies.
2. Feedback hypergraph: identifiable causal processes crossing multiple components, with role-labelled directed incidence, timing and evaluation. Shared participants couple loops.
3. Meta-interaction network: loops are themselves addressable participants; relations enable, inhibit, schedule, evaluate or reconfigure other loops. A relation may require multiple loops jointly. The topology can evolve.

A static hypergraph is insufficient to specify causality. Each interaction needs an operational transition, preconditions, duration, propagation and observable effects. A cyclic dependency does not establish a realizable feedback process. Distinguish structural declarations from execution evidence.

A reusable library is a mechanism definition; instances have separate runtime state. Shared code can create correlated defects, but resource contention requires runtime coupling. Components need not be agents, optimizers or controllers.

## Multi-timescale contracts

A loop may have a sampling interval, observation age bound, decision duration, execution duration, effect delay, settling time, deadline, prediction horizon, resource commitment and reconfiguration window. They are distinct quantities. Faster computation may help while faster output can overwhelm a slower participant; mediation through sampling, persistence, buffering and abstraction may preserve the relevant distinctions.

For a proposed operation starting at s, each required condition must hold on its appropriate interval, including completion and effect delay. A pointwise intersection of windows is necessary in some cases, not sufficient for a durational action. Sequential latency is additive; parallel work is constrained by critical paths and shared resources. Temporal margin = deadline minus predicted effect time, with uncertainty retained.

## Coupled viability

Distinguish current constraint satisfaction, a viability kernel (states admitting continued constraint satisfaction over a specified horizon), and a capture basin (states admitting a constraint-respecting path to a target). Local admissibility does not imply joint feasibility. Resource, information, temporal, control and recovery margins are distinct; do not aggregate without justification.

Support mechanisms consume resources themselves. Maintenance may be incompatible with operation unless another mechanism creates a compatible window. A backup can generate a maintenance opportunity without adding new hardware. A window is a condition-bearing interval, not merely a scheduled appointment.

## Capability generation and reconfiguration

A capability requires an implemented, accessible and timely operation with adequate prerequisites. Composition may generate new capabilities, but can also introduce constraints. Structural change has a trajectory: valid initial and final configurations do not guarantee a safe transition. Check in-flight work, state migration, compatibility, resource consumption and rollback limits.

Observation, diagnosis, model revision, policy adaptation, architectural change and objective review are distinguishable correction responsibilities. Higher-level correction is not necessarily centralized or slower. No controller is assumed omniscient. Keep the evaluator distinct from the participant's available evidence.

## Representation and simulation

The simulator owns virtual time and environment ground truth; participants should receive only declared observations. Host runtime measures simulator performance, not modeled delay. Typed events and explicit deterministic ordering enable replay. Future extensions should separate mechanism implementation, instance, interaction, loop identity, joint relation and topology revision. Prefer native Rust composition to an invented universal DSL until actual requirements justify it.

Views should be projections of the same trace: component graph, loop hypergraph, temporal timeline, margins, resources, capability availability, diagnosis and architecture history. A human or AI may participate via bounded observation and intervention interfaces; neither is presumed the center.
