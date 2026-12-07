# Heterogeneous loop organization

## What is being modeled?

The main object is the organization of interacting feedback processes, not the maximization of a chosen resource or a single agent's objective. More loops are neither automatically better nor intrinsically undesirable. The question is when additional regulation, sensing, mediation or recovery changes the possibilities of the coupled whole, and at what cost.

A component is an implemented mechanism with local state and interfaces. An interaction is a realized or realizable causal transition between participants. A feedback loop is an identifiable organization of interactions containing a causal return path. A joint relation describes conditions or effects involving several participants together. A loop can be a participant in such a relation, and coherent loop organizations can expose interfaces to other organizations.

The component graph, loop hypergraph and meta-interaction network are complementary projections of an implemented system, not three unrelated ontologies. Hyperedge membership alone does not establish feedback, direction, causality or feasibility. Distinguish cycles in a diagram from executed feedback over time.

## Correction responsibilities

These are candidate responsibilities, not a required count of controllers or a fixed hierarchy. Several responsibilities may share one mechanism; one responsibility may require multiple mechanisms.

| Responsibility | What can be corrected |
|---|---|
| Sensor calibration | Correspondence between signal and measurement |
| Sampling | Frequency, modality and timing of acquisition |
| Attention and selection | Which observations receive processing |
| Estimation | Representation of current conditions |
| Prediction | Model of future conditions |
| Model revision | Variables, dependencies and applicable regimes |
| Action | Current physical or computational trajectory |
| Policy | Selection of future actions |
| Interface | Representation, timing and communication modality |
| Resources | Access, allocation and replenishment |
| Recovery | Restoration of disrupted functionality |
| Capability | Which actions can actually be performed |
| Architecture | Participants, links and distribution of responsibility |
| Timing | Compatibility of observations, actions and deadlines |
| Evaluation | Evidence, applicability and adequacy of criteria |
| Objective review | Whether specified outcomes remain relevant |
| Governance | Who or what may commit a change |

The loops can interact horizontally and recursively. A sampling controller may change the information available to estimation; estimation may reveal that sampling should change. An interface adaptation may reduce demand on human attention while requiring additional phone computation. An evaluator can discover a missing distinction without itself being able to establish the cause.

## Coupling types

| Coupling | Example in the prospective testbed |
|---|---|
| Resource | Navigation and communication draw from the same battery |
| Informational | Route selection depends on position estimates |
| Temporal | A warning must arrive before a turn or departure |
| Structural | A display failure removes an interaction channel |
| Objective | Faster arrival may conflict with maintaining reserves |
| Regulatory | A reported fatigue state may trigger a different pace |
| Generative | Combining position and map information enables navigation |
| Inhibitory | Notification filtering suppresses avoidable interruptions |
| Substitutive | Audio guidance replaces a visual guidance path when appropriate |
| Regenerative | Charging restores availability of device capabilities |

A relation can combine several of these types. Resource sharing is not the same as source-code reuse. An observation can support several loops without necessarily being consumed by the first reader, while producing, transmitting or interpreting it may consume resources.

## Managing entanglement

Do not minimize loop count or maximize connectivity. Test whether a new loop reduces or increases the work, uncertainty, delay and dependencies of the coupled system.

- Encapsulation and abstraction expose relevant distinctions, not all internal state.
- Typed interfaces declare units, timing, validity, effects and failure conditions.
- Temporal separation, buffering and aggregation mediate rate differences without hiding relevant events.
- Conditional activation, delegation, substitution and dynamic decoupling allow responsibilities to move or disappear when appropriate.
- Traceable causal identities and provenance make conflicts and unresolved causes inspectable.
- Composition allows a coherent group of loops to become a participant in another process through a limited, context-dependent interface.

A group is not automatically coherent because it has been named a subsystem. Its boundary is justified by which interactions can be represented adequately at that interface and which hidden dependencies still matter. Increased internal organization may reduce external operational burden, as when filtering reduces interruptions, but filtering may also remove important signals.

## Proposed Rust representation

Keep reusable mechanisms separate from instances, local state, typed interactions, loop identities, higher-order relations and topology revisions. Do not build a universal agent, mandatory optimizer or bespoke modeling language. Introduce common interfaces only when multiple implemented mechanisms justify them.

A first-class loop record should be able to identify participating instances and roles, input observations and their validity, triggering conditions, causal return paths, effects and resource claims, timing obligations and available evaluators. Runtime coupling must be represented by executed transitions, not only declared links. A higher-order relation may conditionally enable, suspend, reconfigure or substitute multiple loops; a transition must record what changed and when the change became effective.

Virtual time and deterministic ordering enable reproducible comparisons. Simulated durations and host execution times must remain distinct. Explicit event identities should connect traces of component activity, loop activity, constraint margins, scheduling windows and topology changes. A human-facing interface can itself participate in a feedback loop, with its own response time and presentation constraints.

## Scale and failure

Use scenarios with tens or hundreds of loops as a research direction, not a success criterion or a claim about current implementation. Generate populations of reusable mechanisms with overlapping and disjoint dependencies. Independently vary loop count, density, interaction arity, timing ratio, delays, resource contention, observation quality and reconfiguration rate. Compare identical mechanisms under alternative organization.

Measure per-loop and joint constraint violations, deadline misses, stale observations, coordination messages, intervention success, resource costs, recovery time, capability availability, and the effort needed to trace failures. Measure simulator throughput separately from modeled system behavior. Include cases where more loops or stronger coupling worsen outcomes and cases where mediation or removal improves them.

The aim is to learn whether heterogeneous processes can organize into coherent, temporarily coupled, mutually supporting systems without requiring every process to model or control the whole. This is a proposed architecture and experiment agenda, not yet a general runtime.
