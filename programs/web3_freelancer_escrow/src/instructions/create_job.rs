use anchor_lang::prelude::*;

use crate::{
    contexts::CreateJob,
};

pub fn handler(
    ctx: Context<CreateJob>,
    job_id: u64,
    total_milestones: u8,
) -> Result<()> {
    let job = &mut ctx.accounts.job;

    // Basic validation
    require!(total_milestones > 0, ErrorCode::InvalidMilestoneCount);

    // Initialize job state
    job.employer = ctx.accounts.employer.key();
    job.freelancer = ctx.accounts.freelancer.key();
    job.job_id = job_id;
    job.total_milestones = total_milestones;

    Ok(())
}

/* =========================
    ERRORS (local)
========================= */

#[error_code]
pub enum ErrorCode {
    #[msg("Total milestones must be greater than zero")]
    InvalidMilestoneCount,
}