use crate::log::plog;
use crate::util::now;
use parking_lot::{Condvar, Mutex};
use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
use std::time::Duration;

#[derive(Clone, Debug, PartialEq)]
pub struct Action {
    pub cmd: String,
    pub arg: String,
    pub user: String,
}

impl Action {
    pub fn new(cmd: &str, arg: &str, user: &str) -> Action {
        Action { cmd: cmd.to_string(), arg: arg.to_string(), user: user.to_string() }
    }
}

struct Job {
    items: VecDeque<Action>,
    user: String,
    t: f64,
}

#[derive(Default, Clone, Debug)]
pub struct QueueStats {
    pub jobs: u64,
    pub stale: u64,
    pub capped: u64,
    pub overflow: u64,
}

struct Inner {
    prio: VecDeque<Job>,
    users: Vec<(String, VecDeque<Job>)>,
    cur: Option<Job>,
    n: i64,
    stats: QueueStats,
    note_t: HashMap<String, f64>,
}

pub type CfgFn = Arc<dyn Fn(&str, f64) -> f64 + Send + Sync>;

pub struct FairQueue {
    inner: Mutex<Inner>,
    cv: Condvar,
    cfg: CfgFn,
}

impl FairQueue {
    pub fn new(cfg: CfgFn) -> FairQueue {
        FairQueue {
            inner: Mutex::new(Inner { prio: VecDeque::new(), users: Vec::new(), cur: None, n: 0, stats: QueueStats::default(), note_t: HashMap::new() }),
            cv: Condvar::new(),
            cfg,
        }
    }

    fn limit(&self, key: &str, default: f64, lo: f64, hi: f64) -> f64 {
        let v = (self.cfg)(key, default);
        let v = if v.is_nan() { default } else { v };
        v.min(hi).max(lo)
    }

    fn note(&self, g: &mut Inner, kind: &str, user: &str) {
        let t = now();
        if t - g.note_t.get(kind).copied().unwrap_or(0.0) < 10.0 {
            return;
        }
        g.note_t.insert(kind.to_string(), t);
        match kind {
            "capped" => plog("QUEUE", &format!("{} has too many commands waiting - dropped their oldest so their newest runs (total dropped this way: {})", user, g.stats.capped)),
            "stale" => plog("QUEUE", &format!("dropped a command from {} that waited longer than {:.0}s (total: {})", user, self.limit("queue_max_age", 30.0, 3.0, 3600.0), g.stats.stale)),
            _ => plog("QUEUE", &format!("queue full - dropped the oldest command from {}, the viewer with the most waiting (total: {})", user, g.stats.overflow)),
        }
    }

    fn viewer_jobs(g: &Inner) -> usize {
        g.users.iter().map(|(_, d)| d.len()).sum()
    }

    pub fn put(&self, a: Action) {
        let u = a.user.clone();
        self.put_job(vec![a], &u, true);
    }

    pub fn put_job(&self, items: Vec<Action>, user: &str, prio: bool) {
        if items.is_empty() {
            return;
        }
        let count = items.len() as i64;
        let job = Job { items: items.into(), user: user.to_string(), t: now() };
        let mut g = self.inner.lock();
        if prio {
            g.prio.push_back(job);
        } else {
            let key = user.to_lowercase();
            let cap = self.limit("queue_per_user", 2.0, 1.0, 20.0) as usize;
            let idx = match g.users.iter().position(|(k, _)| *k == key) {
                Some(i) => i,
                None => {
                    g.users.push((key.clone(), VecDeque::new()));
                    g.users.len() - 1
                }
            };
            while g.users[idx].1.len() >= cap {
                let old = g.users[idx].1.pop_front().unwrap();
                g.n -= old.items.len() as i64;
                g.stats.capped += 1;
                self.note(&mut g, "capped", user);
            }
            g.users[idx].1.push_back(job);
            let maxjobs = self.limit("queue_max_jobs", 150.0, 10.0, 5000.0) as usize;
            while Self::viewer_jobs(&g) + 1 > maxjobs && !g.users.is_empty() {
                let mut big = 0;
                for (i, (_, d)) in g.users.iter().enumerate() {
                    if d.len() > g.users[big].1.len() {
                        big = i;
                    }
                }
                let old = g.users[big].1.pop_front().unwrap();
                g.n -= old.items.len() as i64;
                if g.users[big].1.is_empty() {
                    g.users.remove(big);
                }
                g.stats.overflow += 1;
                let ou = old.user.clone();
                self.note(&mut g, "overflow", &ou);
            }
        }
        g.n += count;
        g.stats.jobs += 1;
        self.cv.notify_one();
    }

    fn next_job(&self, g: &mut Inner) -> Option<Job> {
        if let Some(j) = g.prio.pop_front() {
            return Some(j);
        }
        let max_age = self.limit("queue_max_age", 30.0, 3.0, 3600.0);
        let t = now();
        while !g.users.is_empty() {
            let (key, mut dq) = g.users.remove(0);
            let job = dq.pop_front();
            if !dq.is_empty() {
                g.users.push((key, dq));
            }
            let Some(job) = job else { continue };
            if t - job.t > max_age {
                g.n -= job.items.len() as i64;
                g.stats.stale += 1;
                let u = job.user.clone();
                self.note(g, "stale", &u);
                continue;
            }
            return Some(job);
        }
        None
    }

    pub fn get(&self, timeout: Duration) -> Option<Action> {
        let end = std::time::Instant::now() + timeout;
        let mut g = self.inner.lock();
        loop {
            if g.cur.as_ref().map(|c| c.items.is_empty()).unwrap_or(false) {
                g.cur = None;
            }
            if g.cur.is_none() {
                g.cur = self.next_job(&mut g);
            }
            if let Some(c) = g.cur.as_mut() {
                if let Some(a) = c.items.pop_front() {
                    g.n -= 1;
                    return Some(a);
                }
            }
            if self.cv.wait_until(&mut g, end).timed_out() {
                return None;
            }
        }
    }

    pub fn qsize(&self) -> usize {
        self.inner.lock().n.max(0) as usize
    }

    pub fn clear(&self) -> usize {
        let mut g = self.inner.lock();
        let n = g.n.max(0) as usize;
        g.prio.clear();
        g.users.clear();
        g.cur = None;
        g.n = 0;
        n
    }

    pub fn waiting_viewers(&self) -> usize {
        self.inner.lock().users.len()
    }

    pub fn pending_for(&self, user: &str) -> usize {
        let key = user.to_lowercase();
        let g = self.inner.lock();
        let mut n = g.cur.as_ref().filter(|c| c.user.to_lowercase() == key).map(|c| c.items.len()).unwrap_or(0);
        n += g.users.iter().filter(|(k, _)| *k == key).flat_map(|(_, d)| d.iter()).map(|j| j.items.len()).sum::<usize>();
        n += g.prio.iter().filter(|j| j.user.to_lowercase() == key).map(|j| j.items.len()).sum::<usize>();
        n
    }

    pub fn stats(&self) -> QueueStats {
        self.inner.lock().stats.clone()
    }
}
