# Regression experiment: adaptive computational infrastructure

This existing scenario isolates shared power, thermal feedback and generated maintenance opportunities. It remains a small executable regression case. It does not define the general architecture or the principal research environment; see [human–phone–environment](human-phone-environment.md) for the broader proposed testbed.

A deliberately bounded, deterministic shared scenario rather than independent arithmetic examples. One primary compute node and one installed standby share a power budget. Work arrives with deadlines. The primary produces heat and accumulates wear when processing; cooling competes with compute and preparation for power. Delayed observations drive cooling and coordination. The standby needs consecutive powered preparation ticks before it can serve work. Primary maintenance takes multiple ticks and restores wear; routing to a ready standby permits continued service during maintenance.

## Timing and units

Virtual ticks are abstract equal-duration intervals. Work, power, heat and wear are dimensionless model units, not calibrated physical quantities. Demand is one job per tick, with an additional job during the burst. Each job requires two work units and has an absolute exclusive deadline six ticks after arrival. A completed job is counted at the end of its processing tick. Outstanding jobs at the horizon are reported, not silently counted as successes or misses.

Tick order: arrivals and expiry; periodic sampling; delivery of delayed samples; slower policy update; allocate cooling, standby preparation, maintenance and service within the shared budget; advance plant state; record trace. A maintenance operation requires the standby to have been ready at the beginning of the tick under coordinated policy. Preparation consumes power on consecutive ticks and is reset if interrupted. Maintenance cannot process primary jobs. Thermal threshold and wear limit constrain primary service; maintenance restores wear, not temperature.

## Comparisons

- local: thermal control and primary maintenance react to local delayed measurements; standby is not prepared.
- aggressive: request maximum primary compute and cooling, with reactive maintenance; no standby preparation.
- coordinated: reserve power for backup preparation when observed wear approaches the maintenance threshold; route to backup before maintenance; then restore primary service.

Same installed hardware, arrivals, initial state and power budget. Policy overhead is charged as one power unit on coordinated policy-update ticks. The comparison is not a proof of superiority; sweep observation delay, power budget, preparation duration and horizon. Compare completed, expired, pending, service interruptions, peak heat, power and maintenance ticks. The CSV records each tick's sample age, allocations, route, preparation and maintenance state. Independent tests check accounting, deadlines, determinism and generated maintenance opportunities.

## Boundaries

The first implementation is a scenario-specific fixed-step model with explicit loop interactions, not a generic event engine or dynamically editable hypergraph. Policies are supplied, not learned. No real-time or physical safety guarantees. Maintenance is simplified, the queue is shared without migration latency, backup wear and thermal dynamics are omitted, and the coordinated policy knows the plant's thresholds. Future experiments must introduce partial diagnostic uncertainty, explicit migration costs and independently calibrated plant dynamics before making broader claims.
