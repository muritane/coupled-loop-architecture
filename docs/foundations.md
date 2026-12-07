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


## Heterogeneous loops, not a prescribed controller stack

Sensing, modeling and action are themselves organizations of processes. A sampling policy, calibration routine, estimate, model-selection procedure, communication interface, action policy and evaluator may each have its own feedback. Not every operation is a loop: identify a return path by which consequences influence subsequent behavior. Memory, abstraction and reusable code can participate in loops without being controllers themselves.

A loop can regulate a relationship rather than an isolated variable: observation validity relative to a decision deadline, compatibility between versions, correspondence between a model and a phenomenon, or the coordination of several participants. Distinguish shared component membership, causal influence, joint prerequisites and higher-order regulation. Do not assume one loop per component or one global hierarchy. A loop may contain smaller loops, overlap other loops, and temporarily participate in different organizations.

See [loop organization](loop-organization.md) for the proposed representation, coupling types, boundaries and scale experiments.

## Quantities and margins are domain-specific

Heat is a useful physical example because dissipation, accumulation, delayed effects and cooling generate measurable coupling. Conventional computation ultimately dissipates most of its consumed electrical energy as heat; dissipation is not simply a defect of an imperfect algorithm. Heat is not privileged as a universal state variable. Water reserves, battery charge, queued work, communication availability, model discrepancy and available attention are different quantities and require distinct definitions, measurement channels and dynamics. In particular, uncertainty and inconsistency are not literally conserved substances or necessarily monotonically accumulating stocks.

For a declared resource and horizon, an illustrative inventory relation is reserve(t) + cumulative accessible replenishment(t, h) - cumulative demand(t, h). Requirements must hold throughout the relevant interval, not merely at its endpoint. Accessibility depends on location, timing, capability and uncertainty. This expression is applicable only to resources with a justified inventory model; it does not turn human attention, fatigue or knowledge into interchangeable scalar commodities.

## Human–computational synergy

A human and a computing device can be complementary rather than interchangeable. The device may provide observations, calculation, storage, reminders and communication; the human may provide bodily movement, contextual interpretation, preferences, consent and local observations. These are possible contributions, not fixed universal divisions of competence. The joint capability depends on the communication and action interfaces, validity of available evidence, consent, temporal compatibility and actual resources. It need not imply a shared objective.

A richer simulation should examine when tasks can be delegated, combined, substituted or decoupled and when an apparent improvement consumes some other margin. Human physiology and behavior must not be asserted from convenient simulation parameters. Any numerical human model is a declared proxy until independently validated.
