use coupled_loop_architecture::{simulate, Config, Policy};

fn main() {
    let mut args = std::env::args().skip(1);
    let policy = match args.next().as_deref() {
        None | Some("coordinated") => Policy::Coordinated,
        Some("local") => Policy::Local,
        Some("aggressive") => Policy::Aggressive,
        _ => { eprintln!("usage: coupled-loop-architecture [coordinated|local|aggressive] [--trace]"); std::process::exit(2); }
    };
    let trace = match args.next().as_deref() {
        None => false,
        Some("--trace") => true,
        _ => { eprintln!("expected --trace"); std::process::exit(2); }
    };
    if args.next().is_some() { eprintln!("unexpected argument"); std::process::exit(2); }
    let r = simulate(Config::default(), policy);
    if trace {
        println!("time,heat,wear,observation_age,cooling,prep,ready,maintenance,primary_work,backup_work,power_used,completed,expired,pending");
        for t in r.trace {
            println!("{},{},{},{},{},{},{},{},{},{},{},{},{},{}", t.time, t.heat, t.wear,
                t.observation_age.map(|a| a.to_string()).unwrap_or_default(), t.cooling, t.prep,
                t.ready, t.maintenance, t.primary_work, t.backup_work, t.power_used,
                t.completed, t.expired, t.pending);
        }
    } else {
        println!("policy={policy:?} arrived={} completed={} expired={} pending={} peak_heat={} power_used={} maintenance_ticks={} interrupted_ticks={}",
            r.arrived, r.completed, r.expired, r.pending, r.peak_heat, r.power_used, r.maintenance_ticks, r.interrupted_ticks);
    }
}
