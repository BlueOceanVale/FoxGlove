use serde::Deserialize;

#[derive(Deserialize)]
pub struct jobstruct{
    pub jobid: i16,
    pub status: jobstatus,
    pub maxretries: i8,
}

#[derive(Deserialize)]
pub enum jobstatus {
    Pending,
    Failed,
    Completed,
}