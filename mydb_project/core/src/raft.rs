use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct LogEntry {
    pub key: u64,
    pub value: Vec<u8>,
}

pub struct RaftNode {
    pub id: u64,
    pub term: u64,
    pub log: Arc<Mutex<Vec<LogEntry>>>,
    pub is_leader: bool,
}

impl RaftNode {
    pub fn new(id: u64) -> Self {
        Self {
            id,
            term: 0,
            log: Arc::new(Mutex::new(Vec::new())),
            is_leader: false,
        }
    }

    pub fn append_entry(&self, entry: LogEntry, peers: &[Arc<RaftNode>]) {
        if !self.is_leader {
            return;
        }

        let mut success = 1;

        for p in peers {
            let mut log = p.log.lock().unwrap();
            log.push(entry.clone());
            success += 1;
        }

        // quorum commit
        if success > peers.len() / 2 {
            self.log.lock().unwrap().push(entry);
        }
    }
}