use std::thread;
use std::time::{Duration, Instant};
use sysinfo::System;

fn collect_cpu_usage(duration_secs: u64, interval_secs: u64) -> Vec<f32> {
    let mut system = System::new();
    let mut usage = Vec::new();
    let end_time = Instant::now() + Duration::from_secs(duration_secs);
    
    // Initial refresh to populate CPU data
    system.refresh_cpu_all();
    thread::sleep(Duration::from_millis(200)); // Brief initial wait
    
    while Instant::now() < end_time {
        system.refresh_cpu_all();
        thread::sleep(Duration::from_secs(interval_secs));
        
        // Calculate average CPU usage across all cores
        let cpus = system.cpus();
        if !cpus.is_empty() {
            let total_usage: f32 = cpus.iter().map(|cpu| cpu.cpu_usage()).sum();
            let avg_usage = total_usage / cpus.len() as f32;
            usage.push(avg_usage);
        }
    }
    
    usage
}

fn sparkline(data: &[f32], width: usize) -> String {
    if data.is_empty() {
        return String::new();
    }
    
    let max_val = data.iter().fold(0.0f32, |acc, &x| acc.max(x));
    if max_val == 0.0 {
        return "▁".repeat(width);
    }
    
    let chars = ['▁', '▂', '▃', '▅', '▆', '▇'];
    let scaled: Vec<usize> = data.iter()
        .map(|&x| ((x / max_val) * (chars.len() - 1) as f32) as usize)
        .collect();
    
    scaled.iter()
        .take(width)
        .map(|&i| chars[i])
        .collect()
}

fn main() {
    // Collect CPU usage for 30 seconds, every 1 second
    let usage = collect_cpu_usage(30, 1);
    
    println!("CPU Usage History:");
    println!("{}", sparkline(&usage, 50));
    
    if !usage.is_empty() {
        let average: f32 = usage.iter().sum::<f32>() / usage.len() as f32;
        println!("Average: {:.1}%", average);
    }
}
