use anchor_lang::prelude::*;

pub mod instructions;
pub mod contexts;
pub mod state;
pub mod helpers;
pub mod errors;

use contexts::*;

declare_id!("GqZBwF1RAVtpRRFhnvkfu4Qt5MzziWN7Res9AaL9yQ3o");

#[program]
pub mod web3_freelancer_escrow {
    use super::*;

    pub fn create_job(
        ctx: Context<CreateJob>,
        job_id: u64,
        total_milestones: u8,
    ) -> Result<()> {
        instructions::create_job::handler(ctx, job_id, total_milestones)
    }

    pub fn fund_milestone(
        ctx: Context<FundMilestone>,
        index: u8,
        amount: u64,
        deadline: i64,
    ) -> Result<()> {
        instructions::fund_milestone::handler(ctx, index, amount, deadline)
    }

    pub fn approve_milestone(
        ctx: Context<ApproveMilestone>,
    ) -> Result<()> {
        instructions::approve_milestone::handler(ctx)
    }

    pub fn cancel_milestone(
        ctx: Context<CancelMilestone>,
    ) -> Result<()> {
        instructions::cancel_milestone::handler(ctx)
    }
}