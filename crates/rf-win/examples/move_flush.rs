//! Times a move to another drive and how much of it is the final write to the disk (Veloz).
//! `move_flush <source root> <destination root> <files> <bytes each>` (both roots must be new folders)
use rf_win::fileops::{Tracker, Transfer};
use std::path::PathBuf;
use std::sync::{Arc, atomic::AtomicBool};
use std::time::Instant;

struct Out;
impl log::Log for Out {
    fn enabled(&self, _: &log::Metadata) -> bool { true }
    fn log(&self, r: &log::Record) {
        let m = r.args().to_string();
        if m.contains("written to the disk") || r.level() <= log::Level::Warn { println!("   {m}"); }
    }
    fn flush(&self) {}
}

fn main() {
    log::set_logger(&Out).unwrap();
    log::set_max_level(log::LevelFilter::Info);
    let a: Vec<String> = std::env::args().skip(1).collect();
    let (from, to, n, size) = (PathBuf::from(&a[0]), PathBuf::from(&a[1]), a[2].parse::<usize>().unwrap(), a[3].parse::<usize>().unwrap());
    std::fs::create_dir(&from).expect("a new source root");
    std::fs::create_dir(&to).expect("a new destination root");
    let tree = from.join("tree");
    let data: Vec<u8> = (0..size).map(|i| (i * 31 % 251) as u8).collect();
    for i in 0..n {
        let d = tree.join(format!("{:03}", i / 100));
        if i % 100 == 0 { std::fs::create_dir_all(&d).unwrap(); }
        std::fs::write(d.join(format!("{i}.bin")), &data).unwrap();
    }
    let tracker = Arc::new(Tracker::new(Box::new(|_, _, _| {}), Arc::new(AtomicBool::new(false))));
    let t = Instant::now();
    let ok = rf_win::fastcopy::transfer(Transfer::Move, &[tree.clone()], &to, tracker).unwrap();
    println!("{n} x {size}: {:.2} s, ok {ok}, source gone {}", t.elapsed().as_secs_f64(), !tree.exists());
    let good = (0..n).all(|i| std::fs::read(to.join("tree").join(format!("{:03}", i / 100)).join(format!("{i}.bin"))).is_ok_and(|b| b == data));
    println!("   contents identical: {good}");
    let _ = std::fs::remove_dir_all(&from);
    let _ = std::fs::remove_dir_all(&to);
}
