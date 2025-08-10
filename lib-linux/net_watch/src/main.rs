use std::collections::HashMap;
use sysinfo::{NetworkExt, System, SystemExt};
use std::process::Command;
use std::str;

// Simple struct for connection information
#[derive(Debug, Clone)]
struct NetworkConnection {
    local_addr: String,
    remote_addr: String,
    status: String,
    pid: Option<u32>,
}

impl NetworkConnection {
    fn new(local_addr: String, remote_addr: String, status: String, pid: Option<u32>) -> Self {
        NetworkConnection {
            local_addr,
            remote_addr,
            status,
            pid,
        }
    }
}

fn get_network_connections() -> Vec<NetworkConnection> {
    let mut connections = Vec::new();
    
    // Use netstat command as sysinfo doesn't provide detailed connection info
    #[cfg(unix)]
    {
        if let Ok(output) = Command::new("netstat")
            .args(&["-tuln"])  // TCP/UDP, listening and non-listening, numeric addresses
            .output()
        {
            if let Ok(stdout) = str::from_utf8(&output.stdout) {
                for line in stdout.lines().skip(2) { // Skip header lines
                    let fields: Vec<&str> = line.split_whitespace().collect();
                    if fields.len() >= 4 {
                        let protocol = fields[0];
                        let local = fields[3];
                        let status = if fields.len() > 5 { fields[5] } else { "UNKNOWN" };
                        
                        // Only include TCP connections with established state for simplicity
                        if protocol == "tcp" && status == "ESTABLISHED" {
                            connections.push(NetworkConnection::new(
                                local.to_string(),
                                "N/A".to_string(), // netstat -tuln doesn't show remote for established
                                status.to_string(),
                                None, // PID would need additional parsing
                            ));
                        }
                    }
                }
            }
        }
    }
    
    // Alternative: use ss command on Linux (more detailed)
    #[cfg(target_os = "linux")]
    {
        connections.clear(); // Replace netstat results
        if let Ok(output) = Command::new("ss")
            .args(&["-tuln", "-p"]) // TCP/UDP, listening/non-listening, numeric, show processes
            .output()
        {
            if let Ok(stdout) = str::from_utf8(&output.stdout) {
                for line in stdout.lines().skip(1) { // Skip header
                    let fields: Vec<&str> = line.split_whitespace().collect();
                    if fields.len() >= 5 {
                        let protocol = fields[0];
                        let state = fields[1];
                        let local_addr = fields[4];
                        let remote_addr = if fields.len() > 5 { fields[5] } else { "N/A" };
                        
                        // Parse PID from process info if available
                        let pid = if fields.len() > 6 {
                            parse_pid_from_ss_output(fields[6])
                        } else {
                            None
                        };
                        
                        if protocol == "tcp" && state == "ESTAB" {
                            connections.push(NetworkConnection::new(
                                local_addr.to_string(),
                                remote_addr.to_string(),
                                state.to_string(),
                                pid,
                            ));
                        }
                    }
                }
            }
        }
    }
    
    // Fallback: simple approach using /proc/net/tcp on Linux
    #[cfg(target_os = "linux")]
    if connections.is_empty() {
        connections = read_proc_net_tcp();
    }
    
    connections
}

#[cfg(target_os = "linux")]
fn parse_pid_from_ss_output(process_field: &str) -> Option<u32> {
    // ss output format: "users:(("process_name",pid=1234,fd=5))"
    if let Some(start) = process_field.find("pid=") {
        let pid_str = &process_field[start + 4..];
        if let Some(end) = pid_str.find(',') {
            pid_str[..end].parse().ok()
        } else {
            pid_str.trim_end_matches(')').parse().ok()
        }
    } else {
        None
    }
}

#[cfg(target_os = "linux")]
fn read_proc_net_tcp() -> Vec<NetworkConnection> {
    let mut connections = Vec::new();
    
    if let Ok(content) = std::fs::read_to_string("/proc/net/tcp") {
        for line in content.lines().skip(1) { // Skip header
            let fields: Vec<&str> = line.split_whitespace().collect();
            if fields.len() >= 4 {
                let local_addr = parse_proc_address(fields[1]);
                let remote_addr = parse_proc_address(fields[2]);
                let state = parse_tcp_state(fields[3]);
                
                if state == "ESTABLISHED" && remote_addr != "0.0.0.0:0" {
                    connections.push(NetworkConnection::new(
                        local_addr,
                        remote_addr,
                        state,
                        None, // Would need to parse /proc/net/tcp more thoroughly for PID
                    ));
                }
            }
        }
    }
    
    connections
}

#[cfg(target_os = "linux")]
fn parse_proc_address(hex_addr: &str) -> String {
    if let Some(colon_pos) = hex_addr.find(':') {
        let (ip_hex, port_hex) = hex_addr.split_at(colon_pos);
        let port_hex = &port_hex[1..]; // Remove colon
        
        if let (Ok(ip_num), Ok(port_num)) = (
            u32::from_str_radix(ip_hex, 16),
            u16::from_str_radix(port_hex, 16)
        ) {
            let ip = format!(
                "{}.{}.{}.{}",
                ip_num & 0xFF,
                (ip_num >> 8) & 0xFF,
                (ip_num >> 16) & 0xFF,
                (ip_num >> 24) & 0xFF
            );
            return format!("{}:{}", ip, port_num);
        }
    }
    hex_addr.to_string()
}

#[cfg(target_os = "linux")]
fn parse_tcp_state(state_hex: &str) -> String {
    match state_hex {
        "01" => "ESTABLISHED".to_string(),
        "02" => "SYN_SENT".to_string(),
        "03" => "SYN_RECV".to_string(),
        "04" => "FIN_WAIT1".to_string(),
        "05" => "FIN_WAIT2".to_string(),
        "06" => "TIME_WAIT".to_string(),
        "07" => "CLOSE".to_string(),
        "08" => "CLOSE_WAIT".to_string(),
        "09" => "LAST_ACK".to_string(),
        "0A" => "LISTEN".to_string(),
        "0B" => "CLOSING".to_string(),
        _ => "UNKNOWN".to_string(),
    }
}

fn print_connection_map(connections: &[NetworkConnection]) {
    println!("Network Connections:");
    for conn in connections {
        let pid_str = match conn.pid {
            Some(pid) => format!("PID: {}", pid),
            None => "PID: N/A".to_string(),
        };
        println!(
            "{} -> {} [{}] ({})",
            conn.local_addr, conn.remote_addr, conn.status, pid_str
        );
    }
}

fn main() {
    let connections = get_network_connections();
    print_connection_map(&connections);
}
