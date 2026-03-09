use anchor_lang::prelude::*;
use crate::state::Job;

#[derive(Accounts)]
#[instruction(job_id: u64)]
pub struct CreateJob<'info> {
    #[account(
        init,
        payer = employer,
        space = 8 + Job::SIZE,
        seeds = [b"job", employer.key().as_ref(), &job_id.to_le_bytes()],
        bump
    )]
    pub job: Account<'info, Job>,

    #[account(mut)]
    pub employer: Signer<'info>,

    /// CHECK: stored only
    pub freelancer: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>,
}