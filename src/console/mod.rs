mod api_export;
mod import_check;
pub mod operations;

use laravel::schedule::{self, Schedule};

/// One cron entry runs all of this every minute (ideas/021).
#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.call(operations::heartbeat).every_minute();
    schedule
        .call(operations::nightly_backup)
        .hourly()
        .when(operations::backup_due);
}
