use anchor_lang::prelude::*;
use crate::state::{Job, Milestone, MilestoneStatus};

#[derive(Accounts)]
pub struct ApproveMilestone<'info> {
    #[account(
        mut,
        has_one = job,
        seeds = [b"milestone", job.key().as_ref(), &[milestone.index]],
        bump,
        constraint = milestone.status == MilestoneStatus::Funded
    )]
    pub milestone: Account<'info, Milestone>,

    pub job: Account<'info, Job>,

    #[account(mut, address = job.employer)]
    pub employer: Signer<'info>,

    /// Escrow ATA (owner = milestone PDA)
    #[account(mut)]
    pub escrow_ata: Account<'info, anchor_spl::token::TokenAccount>,

    /// Platform fee ATA
    #[account(mut)]
    pub platform_ata: Account<'info, anchor_spl::token::TokenAccount>,

    /// Freelancer USDC ATA
    #[account(mut)]
    pub freelancer_ata: Account<'info, anchor_spl::token::TokenAccount>,

    pub token_program: Program<'info, anchor_spl::token::Token>,
}