use std::collections::HashMap;
use sysinfo::{ProcessExt, System, SystemExt};

// Simple struct for process information
#[derive(Debug)]
struct ProcessNode {
    pid: u32,
    name: String,
    ppid: u32,
    children: Vec<ProcessNode>,
}

impl ProcessNode {
    fn new(pid: u32, name: String, ppid: u32) -> Self {
        ProcessNode {
            pid,
            name,
            ppid,
            children: Vec::new(),
        }
    }
}

fn build_process_tree() -> HashMap<u32, ProcessNode> {
    let mut system = System::new_all();
    system.refresh_processes();
    
    let mut processes: HashMap<u32, ProcessNode> = HashMap::new();
    
    // Collect process information
    for (pid, process) in system.processes() {
        let pid_u32 = usize::from(*pid) as u32;
        let name = process.name().to_string();
        let ppid = match process.parent() {
            Some(parent_pid) => usize::from(parent_pid) as u32,
            None => 0,
        };
        
        processes.insert(pid_u32, ProcessNode::new(pid_u32, name, ppid));
    }
    
    // Build tree structure - we need to work with owned data
    let mut tree: HashMap<u32, ProcessNode> = HashMap::new();
    let mut parent_child_map: HashMap<u32, Vec<u32>> = HashMap::new();
    
    // First pass: collect parent-child relationships
    for (pid, node) in &processes {
        if processes.contains_key(&node.ppid) {
            parent_child_map.entry(node.ppid).or_insert_with(Vec::new).push(*pid);
        } else {
            // Root process - will be moved to tree later
        }
    }
    
    // Second pass: build the actual tree
    let mut processed_nodes: HashMap<u32, ProcessNode> = HashMap::new();
    
    // Helper function to recursively build tree
    fn build_node_with_children(
        pid: u32,
        processes: &HashMap<u32, ProcessNode>,
        parent_child_map: &HashMap<u32, Vec<u32>>,
        processed: &mut HashMap<u32, ProcessNode>,
    ) -> Option<ProcessNode> {
        if processed.contains_key(&pid) {
            return None; // Already processed
        }
        
        if let Some(node_data) = processes.get(&pid) {
            let mut node = ProcessNode::new(node_data.pid, node_data.name.clone(), node_data.ppid);
            
            // Add children
            if let Some(child_pids) = parent_child_map.get(&pid) {
                for &child_pid in child_pids {
                    if let Some(child_node) = build_node_with_children(
                        child_pid, 
                        processes, 
                        parent_child_map, 
                        processed
                    ) {
                        node.children.push(child_node);
                    }
                }
            }
            
            processed.insert(pid, ProcessNode::new(0, String::new(), 0)); // Mark as processed
            Some(node)
        } else {
            None
        }
    }
    
    // Build root nodes
    for (pid, node) in &processes {
        if !processes.contains_key(&node.ppid) {
            if let Some(root_node) = build_node_with_children(*pid, &processes, &parent_child_map, &mut processed_nodes) {
                tree.insert(*pid, root_node);
            }
        }
    }
    
    tree
}

fn print_tree(node: &ProcessNode, depth: usize) {
    let prefix = "  ".repeat(depth) + "└─ ";
    println!("{}{} (PID: {})", prefix, node.name, node.pid);
    
    for child in &node.children {
        print_tree(child, depth + 1);
    }
}

fn main() {
    let tree = build_process_tree();
    
    for node in tree.values() {
        if node.ppid == 0 {  // Root processes
            print_tree(node, 0);
        }
    }
}
