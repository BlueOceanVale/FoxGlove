use serde::Deserialize;

#[derive(Deserialize)]
pub struct jobstruct{
    pub jobid: i16,
    pub status: jobstatus,
    pub maxretries: i8,
    pub jobtype: jobtype,
}

pub struct ClaimedJob {
    jobid: String,
    jobtype: jobtype,
    retries: i32,
    maxretries: i32,
}

#[derive(Deserialize, sqlx::Type)]
#[sqlx(type_name = "TEXT")]
pub enum jobstatus {
    Pending,
    Failed,
    Completed,
    Running,
}

#[derive(Deserialize, sqlx::Type)]
#[sqlx(type_name = "TEXT")]
pub enum jobtype {
    Email,
    Report,
    Files
}