use std::fs;
use std::thread;
use std::time::{Duration, Instant};

struct CpuTimes {
    user: u64,
    nice: u64,
    system: u64,
    idle: u64,
    iowait: u64,
    irq: u64,
    softirq: u64,
}

impl CpuTimes {
    fn total(&self) -> u64 {
        self.user + self.nice + self.system + self.idle + self.iowait + self.irq + self.softirq
    }
    
    fn active(&self) -> u64 {
        self.total() - self.idle - self.iowait
    }
}

fn read_cpu_stats() -> Result<CpuTimes, Box<dyn std::error::Error>> {
    let contents = fs::read_to_string("/proc/stat")?;
    let first_line = contents.lines().next().ok_or("No CPU line found")?;
    
    let parts: Vec<&str> = first_line.split_whitespace().collect();
    if parts.len() < 8 {
        return Err("Invalid CPU stats format".into());
    }
    
    Ok(CpuTimes {
        user: parts[1].parse()?,
        nice: parts[2].parse()?,
        system: parts[3].parse()?,
        idle: parts[4].parse()?,
        iowait: parts[5].parse()?,
        irq: parts[6].parse()?,
        softirq: parts[7].parse()?,
    })
}

fn calculate_cpu_percent(prev: &CpuTimes, curr: &CpuTimes) -> f32 {
    let prev_active = prev.active();
    let prev_total = prev.total();
    let curr_active = curr.active();
    let curr_total = curr.total();
    
    let total_diff = curr_total - prev_total;
    let active_diff = curr_active - prev_active;
    
    if total_diff == 0 {
        return 0.0;
    }
    
    (active_diff as f32 / total_diff as f32) * 100.0
}

fn collect_cpu_usage(duration_secs: u64, interval_secs: u64) -> Vec<f32> {
    let mut usage = Vec::new();
    let end_time = Instant::now() + Duration::from_secs(duration_secs);
    
    // Get initial reading
    let mut prev_stats = match read_cpu_stats() {
        Ok(stats) => stats,
        Err(_) => return usage,
    };
    
    thread::sleep(Duration::from_secs(1)); // Initial wait for meaningful data
    
    while Instant::now() < end_time {
        match read_cpu_stats() {
            Ok(curr_stats) => {
                let cpu_percent = calculate_cpu_percent(&prev_stats, &curr_stats);
                usage.push(cpu_percent);
                prev_stats = curr_stats;
            }
            Err(_) => break,
        }
        
        thread::sleep(Duration::from_secs(interval_secs));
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
        .map(|&x| {
            let normalized = x / max_val;
            let index = (normalized * (chars.len() - 1) as f32) as usize;
            index.min(chars.len() - 1)
        })
        .collect();
    
    scaled.iter()
        .take(width)
        .map(|&i| chars[i])
        .collect()
}

fn main() {
    println!("Collecting CPU usage for 30 seconds...");
    
    // Collect CPU usage for 30 seconds, every 1 second
    let usage = collect_cpu_usage(30, 1);
    
    if usage.is_empty() {
        println!("Failed to collect CPU data");
        return;
    }
    
    println!("CPU Usage History:");
    println!("{}", sparkline(&usage, 50));
    
    let average: f32 = usage.iter().sum::<f32>() / usage.len() as f32;
    println!("Average: {:.1}%", average);
    println!("Samples collected: {}", usage.len());
}
