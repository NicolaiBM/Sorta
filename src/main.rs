use nix::sys::signal::{SigSet, Signal};

fn main() -> nix::Result<()> {
    let mut signals = SigSet::empty();

    signals.add(Signal::SIGINT);
    signals.add(Signal::SIGTERM);

    signals.thread_block()?;

    println!("Sorta started");

    let signal = signals.wait()?;

    println!("Sorta stopping ({signal:?})");

    Ok(())
}