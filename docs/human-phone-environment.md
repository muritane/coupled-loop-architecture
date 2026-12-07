# Human–phone–environment research scenario

**Status: proposed experimental environment, not implemented or a validated human model.**

## Why this environment?

The existing infrastructure scenario is useful for regression, but heat and maintenance alone expose too few kinds of sensing, modeling, interpretation and intervention. A traveling human interacting with a phone and a changing environment introduces heterogeneous participants with different mechanisms, resources, observations, timescales and possibly different objectives.

The aim is not merely route optimization or a digital twin of a person. It is to observe the organization and reorganization of interacting feedback processes. Reaching a destination is one possible task. The participants may also reconsider, postpone or abandon it, subject to appropriate authority.

## Participants and interfaces

| Participant | Illustrative capabilities and limitations |
|---|---|
| Human | Local perception, movement, contextual interpretation, stated intentions and preferences; bounded time and attention; reported resource needs |
| Phone | Position sensing, clock, maps, local computation, storage, communication, visual/audio interfaces; bounded battery, connectivity and processing |
| Environment | Roads, obstacles, schedules, weather, resource locations, communication coverage and changing opportunities |
| Other participants | Transport, shops, charging points and communication partners with their own access and timing conditions |

No participant has the simulator's full state. The human representation should initially be a simplified proxy for a participant with observations and actions, not a biological or psychological explanation. Inputs such as fatigue and thirst may be synthetic reports or explicitly modeled variables; do not infer actual human condition from a phone without appropriate evidence. Human authority and consent are distinct from computational feasibility. No live location or personal information is required for the initial experiment.

## Candidate feedback organization

The following are candidate loops to instantiate and inspect, not a mandatory decomposition. Timescales are illustrative categories and may overlap.

| Process | Example return path | Illustrative timescale |
|---|---|---|
| Motor regulation | movement → sensory feedback → movement adjustment | subsecond–seconds |
| Perceptual selection | scene and task → selected observation → revised selection | subsecond–minutes |
| Device interaction | input → response → perceived response → next input | milliseconds–seconds |
| Position estimation | motion and observations → estimate → discrepancy → revised estimate | seconds |
| Sensor scheduling | uncertainty and battery → sample rate → readings and energy cost | seconds–minutes |
| Observation validation | conflicting signals → check or alternate modality → revised confidence | seconds–minutes |
| Navigation | position estimate and route → guidance → movement → new position | seconds–hours |
| Orientation | landmarks and map → orientation hypothesis → further observations | seconds–minutes |
| Communication | message → response or timeout → retry or alternative | seconds–days |
| Battery management | load and charge → mode selection → consumption and charge state | seconds–hours |
| Resource acquisition | reserve estimate and opportunities → acquisition → changed reserves | minutes–hours |
| Pace/recovery | reported condition and demand → pace/rest decision → subsequent condition | minutes–hours |
| Planning | predicted opportunities and commitments → plan → outcomes → revision | minutes–days |
| Memory/learning | experience and later retrieval performance → retention or strategy revision | variable |
| Interface adaptation | missed or burdensome guidance → modality change → subsequent interaction | variable |
| Delegation | performance and availability → responsibility allocation → new performance | variable |
| Objective review | consequences and changing intentions → confirmed/revised objective → new plan | variable |
| Maintenance and reconfiguration | degradation or missing capability → repair/change → verification | variable |

A route-guidance capability can arise from jointly accessible map information, position estimation, presentation, interpretation and human movement. None of these alone establishes successful navigation. Whether a joint capability exists must be checked through actual execution and observed consequences.

## One shared scenario, many levers

A participant intends to reach a destination before a transport or appointment deadline. The route crosses regions with different connectivity, walking conditions and replenishment opportunities. Weather, road access and schedules can change. The phone's charge and position observation quality can deteriorate; the participant may report thirst or a need to rest.

| Event | Processes implicated | Alternative interventions |
|---|---|---|
| Position confidence drops | sensing, validation, modeling, guidance | corroborate with landmarks, change sampling, stop and inspect, use offline data |
| Battery margin declines | resource prediction, navigation, interface, planning | reduce sampling, cache data, delegate orientation, charge, change plan |
| Resource need arises | observation, inventory, route and opportunity model | stop nearby, acquire supplies, adjust pace, reconsider destination |
| Road closes | environment observation, diagnosis, model revision, planning | replan, wait, use transport, abandon objective |
| Human learns route | memory, evaluation, delegation, device resource use | reduce dependence on phone guidance where justified |
| Deadline becomes unreachable or objective changes | prediction, evaluation, objective review | renegotiate, postpone or terminate task |

Interventions should modify different parts of the architecture: state, sampling, model, action, interface, policy, task allocation, capability, topology or objective. Do not give each participant all possible actions or full knowledge. Missing observations and unimplemented interventions must remain visible.

## Generated and shared opportunity windows

A café or transport stop can create a joint interval for physical rest, water acquisition, charging, communication, map update and replanning. These are independent possibilities with prerequisites; a café does not guarantee water, electricity, seating, connectivity or permission. A detour consumes time and energy and can itself close a different opportunity.

A planning mechanism may discover a location, predict its availability, adjust a route and thereby generate a window for other loops. Those loops may compete for time, money, attention and device capacity. A shared location or time interval does not establish joint feasibility.

Example conceptual timeline (arbitrary simulated time, not measured):

| Condition or activity | 0–10 | 10–20 | 20–30 | 30–40 | 40–50 |
|---|---|---|---|---|---|
| Travel toward stop | active | active | | | |
| Location accessible | | | yes | yes | |
| Rest opportunity | | | yes | yes | |
| Charging opportunity | | | yes | yes | |
| Map-update opportunity | | | | yes | |
| Travel resumes | | | | | active |

The simulation should distinguish predicted, admissible, reserved, executed, missed and invalidated intervals; include duration and uncertainty, not only start times. Show which loop created or closed a window. Some activities can overlap; others are mutually exclusive or require a precedence relation.

## Sufficiency over trajectories

Declare resource-specific state and dynamics. For a justified stock model, require accessible replenishment and demand to preserve the relevant reserve throughout the horizon. An adequate final reserve does not excuse a shortage before reaching a replenishment point. A full battery does not compensate for an absent map or missing authority; different margins are not interchangeable without a supported transformation.

Attention, fatigue, knowledge and uncertainty should not be treated as literal battery-like quantities without independent justification. For early simulations, prefer measurable proxies such as number of presented messages, response delay, unacknowledged guidance, stated need or observed task performance. Record which proxy is supplied, what it omits and what the resulting experiment can establish.

## Experimental progression

1. Build a deterministic synthetic route environment, with actual and observed positions, finite device charge, bounded action times, deadlines, resource locations and explicit event delays. Keep human decisions initially supplied and documented.
2. Instantiate reusable, independently timed observation, estimation, navigation, resource and interface mechanisms. Expose loop membership and joint conditions, then compare alternative couplings under equivalent resources.
3. Add generated opportunities, partial observability, alternate sensing, offline guidance, delegation and reconfiguration. Charge their costs and evaluate execution with an independent trace.
4. Scale the population of heterogeneous loops and vary coupling and timing as described in [loop organization](loop-organization.md). Introduce model and policy revisions only where their acquisition or modification can be evaluated.
5. Connect synchronized component, loop, opportunity, margin and architecture-history views. A real phone or human-in-the-loop experiment would be a later, consent-based extension, with separate physical timing and validation.

A simplified executable model can establish consequences of its declared mechanisms. It cannot establish physiological validity, optimal human behavior or the superiority of a general multi-loop architecture without appropriate external evidence.
