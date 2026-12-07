use std::collections::VecDeque;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Policy {
    Local,
    Aggressive,
    Coordinated,
}

#[derive(Clone, Copy, Debug)]
pub struct Config {
    pub horizon: u32,
    pub power: u32,
    pub sensor_delay: u32,
    pub prep_ticks: u32,
}

impl Default for Config {
    fn default() -> Self {
        Self { horizon: 100, power: 9, sensor_delay: 2, prep_ticks: 3 }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tick {
    pub time: u32,
    pub heat: u32,
    pub wear: u32,
    pub observation_age: Option<u32>,
    pub cooling: u32,
    pub prep: u32,
    pub ready: bool,
    pub maintenance: bool,
    pub primary_work: u32,
    pub backup_work: u32,
    pub power_used: u32,
    pub completed: u32,
    pub expired: u32,
    pub pending: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Report {
    pub arrived: u32,
    pub completed: u32,
    pub expired: u32,
    pub pending: usize,
    pub peak_heat: u32,
    pub power_used: u64,
    pub maintenance_ticks: u32,
    pub interrupted_ticks: u32,
    pub trace: Vec<Tick>,
}

#[derive(Clone, Copy)]
struct Job { deadline: u32, remaining: u32 }

#[derive(Clone, Copy)]
struct Sample { at: u32, heat: u32, wear: u32 }

fn allocate(budget: &mut u32, requested: u32) -> u32 {
    let granted = (*budget).min(requested);
    *budget -= granted;
    granted
}

fn serve(queue: &mut VecDeque<Job>, units: u32) -> u32 {
    let mut completed = 0;
    for _ in 0..units {
        let Some(job) = queue.front_mut() else { break };
        job.remaining -= 1;
        if job.remaining == 0 {
            queue.pop_front();
            completed += 1;
        }
    }
    completed
}

pub fn simulate(cfg: Config, policy: Policy) -> Report {
    assert!(cfg.prep_ticks > 0 && cfg.horizon <= 1_000_000);
    let mut report = Report::default();
    let mut queue: VecDeque<Job> = VecDeque::new();
    let mut samples: VecDeque<Sample> = VecDeque::new();
    let mut observed: Option<Sample> = None;
    let (mut heat, mut wear, mut prep, mut maintenance_left) = (0u32, 0u32, 0u32, 0u32);
    let mut prepare = false;
    let mut maintenance_requested = false;
    for t in 0..cfg.horizon {
        let arrivals = if (20..40).contains(&t) { 2 } else { 1 };
        for _ in 0..arrivals {
            queue.push_back(Job { deadline: t + 6, remaining: 2 });
        }
        report.arrived += arrivals;
        while queue.front().is_some_and(|j| j.deadline <= t) {
            queue.pop_front();
            report.expired += 1;
        }
        if t % 2 == 0 {
            samples.push_back(Sample { at: t, heat, wear });
        }
        while samples.front().is_some_and(|s| t - s.at >= cfg.sensor_delay) {
            observed = samples.pop_front();
        }
        let mut budget = cfg.power;
        let ready_at_start = prep >= cfg.prep_ticks;
        if t % 3 == 0 {
            if policy == Policy::Coordinated {
                let overhead = allocate(&mut budget, 1);
                if overhead == 1 {
                    if let Some(s) = observed {
                        prepare = s.wear >= 12 || maintenance_left > 0;
                        maintenance_requested = s.wear >= 20;
                    }
                }
            } else if let Some(s) = observed {
                maintenance_requested = s.wear >= 20;
            }
        }
        let cooling_request = if policy == Policy::Aggressive { 3 }
            else if observed.is_some_and(|s| s.heat >= 8) { 3 } else { 1 };
        let cooling = allocate(&mut budget, cooling_request);
        if policy == Policy::Coordinated && prepare && !ready_at_start {
            if budget >= 2 {
                allocate(&mut budget, 2);
                prep += 1;
            } else {
                prep = 0;
            }
        }
        if maintenance_left == 0 && maintenance_requested
            && (policy != Policy::Coordinated || ready_at_start) {
            maintenance_left = 4;
            maintenance_requested = false;
        }
        let maintenance = maintenance_left > 0;
        if maintenance && budget >= 2 {
            allocate(&mut budget, 2);
            maintenance_left -= 1;
            report.maintenance_ticks += 1;
            if maintenance_left == 0 {
                wear = 0;
                maintenance_requested = false;
                prepare = false;
            }
        }
        let demand = queue.iter().map(|j| j.remaining).sum::<u32>();
        let mut primary_work = 0;
        let mut backup_work = 0;
        if maintenance || heat >= 20 || wear >= 32 {
            if ready_at_start {
                backup_work = allocate(&mut budget, demand.min(4));
            }
        } else {
            let limit = if policy == Policy::Aggressive { 6 } else { 4 };
            primary_work = allocate(&mut budget, demand.min(limit));
        }
        if demand > 0 && primary_work + backup_work == 0 {
            report.interrupted_ticks += 1;
        }
        report.completed += serve(&mut queue, primary_work + backup_work);
        heat = (heat + primary_work * 2).saturating_sub(cooling * 3 + 1);
        wear += primary_work;
        report.peak_heat = report.peak_heat.max(heat);
        report.power_used += u64::from(cfg.power - budget);
        report.trace.push(Tick {
            time: t, heat, wear, observation_age: observed.map(|s| t - s.at),
            cooling, prep, ready: ready_at_start, maintenance, primary_work,
            backup_work, power_used: cfg.power - budget, completed: report.completed,
            expired: report.expired, pending: queue.len(),
        });
    }
    report.pending = queue.len();
    report
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conservation_and_budget() {
        for policy in [Policy::Local, Policy::Aggressive, Policy::Coordinated] {
            for power in 0..12 {
                let cfg = Config { power, ..Config::default() };
                let r = simulate(cfg, policy);
                assert_eq!(r.arrived as usize, r.completed as usize + r.expired as usize + r.pending);
                assert!(r.trace.iter().all(|t| t.power_used <= power));
                assert!(r.trace.iter().all(|t| !t.maintenance || t.primary_work == 0));
                assert!(r.trace.iter().all(|t| t.backup_work == 0 || t.ready));
            }
        }
    }

    #[test]
    fn deterministic_replay() {
        let cfg = Config::default();
        assert_eq!(simulate(cfg, Policy::Coordinated), simulate(cfg, Policy::Coordinated));
    }

    #[test]
    fn deadlines_expire_when_power_unavailable() {
        let r = simulate(Config { horizon: 10, power: 0, ..Config::default() }, Policy::Local);
        assert_eq!(r.completed, 0);
        assert_eq!(r.expired, 4);
        assert_eq!(r.pending, 6);
    }

    #[test]
    fn backup_generates_service_during_maintenance() {
        let r = simulate(Config::default(), Policy::Coordinated);
        assert!(r.trace.iter().any(|t| t.maintenance && t.backup_work > 0));
        assert!(r.trace.iter().all(|t| !t.maintenance || t.ready));
        let local = simulate(Config::default(), Policy::Local);
        assert!(local.trace.iter().any(|t| t.maintenance && t.backup_work == 0));
    }

    #[test]
    fn observation_is_delayed() {
        let cfg = Config { sensor_delay: 5, ..Config::default() };
        let r = simulate(cfg, Policy::Local);
        assert!(r.trace[..5].iter().all(|t| t.observation_age.is_none()));
        assert!(r.trace[5..].iter().all(|t| t.observation_age.is_some_and(|a| a >= 5)));
    }
}
