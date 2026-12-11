use serde::Deserialize;

#[derive(Deserialize)]
pub struct jobstruct{
    pub jobid: u16,
    pub status: jobstatus,
    pub maxretries: u8,
}

#[derive(Deserialize)]
pub enum jobstatus {
    Pending,
    Failed,
    Completed,
}