use anchor_lang::prelude::*;
use crate::state::{Job, Milestone, MilestoneStatus};

#[derive(Accounts)]
pub struct CancelMilestone<'info> {
    #[account(
        mut,
        has_one = job,
        constraint = milestone.status == MilestoneStatus::Funded
    )]
    pub milestone: Account<'info, Milestone>,

    pub job: Account<'info, Job>,

    /// Employer can refund after timeout
    #[account(mut, address = job.employer)]
    pub employer: Signer<'info>,

    /// Escrow ATA (owner = milestone PDA)
    #[account(mut)]
    pub escrow_ata: Account<'info, anchor_spl::token::TokenAccount>,

    /// Employer USDC ATA (refund destination)
    #[account(mut)]
    pub employer_ata: Account<'info, anchor_spl::token::TokenAccount>,

    pub token_program: Program<'info, anchor_spl::token::Token>,
}