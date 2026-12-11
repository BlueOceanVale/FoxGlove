use serde::Deserialize;

#[derive(Deserialize)]
pub struct job{
    jobid: u16,
    status: jobstatus,
    maxretries: u8,
}

enum jobstatus {
    Pending,
    Failed,
    Completed,
}