use crate::*;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
#[derive(Default, Clone)]
pub struct Cancellation(pub Arc<AtomicBool>);
impl Cancellation {
    pub fn cancel(&self) {
        self.0.store(true, Ordering::Relaxed);
    }
    pub fn cancelled(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
}
impl Task {
    pub fn scan() -> Self {
        Self {
            id: operation_id("scan"),
            category: "SmartScan".into(),
            operation: "analyze".into(),
            status: TaskStatus::Pending,
            risk: Risk::Safe,
            completed_steps: 0,
            total_steps: 6,
            examined: 0,
            started_at: now(),
            finished_at: None,
            cancellation_state: false,
            warnings: vec![],
            error: None,
            result: serde_json::json!({}),
        }
    }
    pub fn start(&mut self) -> Result<()> {
        if self.status != TaskStatus::Pending {
            return Err(AppError::new(
                "OperationConflict",
                "Invalid task transition",
            ));
        }
        self.status = TaskStatus::Running;
        Ok(())
    }
    pub fn finish(&mut self) {
        self.finished_at = Some(now());
        self.status = if self.cancellation_state {
            TaskStatus::Cancelled
        } else if self.warnings.is_empty() {
            TaskStatus::Completed
        } else {
            TaskStatus::CompletedWithWarnings
        };
    }
}
/// Serial IO-heavy steps provide a strict concurrency limit. Events represent completed work.
pub async fn smart_scan(cancel: Cancellation, mut emit: impl FnMut(&Task)) -> Task {
    let mut task = Task::scan();
    if let Err(e) = task.start() {
        task.error = Some(e);
        task.status = TaskStatus::Failed;
        return task;
    }
    emit(&task);
    let mut result = serde_json::Map::new();
    for (key, query) in [
        ("failed_services", commands::Query::Failed),
        ("orphan_packages", commands::Query::Orphans),
        ("journal", commands::Query::Journal),
        ("package_database", commands::Query::Integrity),
        ("network", commands::Query::Network),
    ] {
        if cancel.cancelled() {
            task.cancellation_state = true;
            break;
        }
        match commands::query(query).await {
            Ok(v) => {
                task.examined += v.lines().count();
                result.insert(key.into(), v.into());
            }
            Err(e) => task.warnings.push(format!("{key}: {e}")),
        }
        task.completed_steps += 1;
        task.result = result.clone().into();
        emit(&task);
    }
    if !task.cancellation_state {
        let path = storage::xdg("XDG_CACHE_HOME", ".cache").map(|p| p.join("thumbnails/normal"));
        match path.and_then(|p| cleaner::plan(&p)) {
            Ok(p) => {
                task.examined += p.examined;
                result.insert(
                    "thumbnail_plan".into(),
                    serde_json::to_value(p).unwrap_or_default(),
                );
            }
            Err(e) => task.warnings.push(format!("thumbnail_cache: {e}")),
        }
        task.completed_steps += 1;
        task.result = result.into();
    }
    task.finish();
    emit(&task);
    task
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_double_start() {
        let mut t = Task::scan();
        t.start().unwrap();
        assert!(t.start().is_err());
        t.cancellation_state = true;
        t.finish();
        assert_eq!(t.status, TaskStatus::Cancelled);
        assert!(t.finished_at.is_some());
    }
}
