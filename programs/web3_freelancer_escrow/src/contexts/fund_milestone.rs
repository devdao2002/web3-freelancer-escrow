use anchor_lang::prelude::*;
use crate::state::{Job, Milestone};

#[derive(Accounts)]
#[instruction(index: u8)]
pub struct FundMilestone<'info> {
    pub job: Account<'info, Job>,

    #[account(
        init,
        payer = employer,
        space = 8 + Milestone::SIZE,
        seeds = [b"milestone", job.key().as_ref(), &[index]],
        bump
    )]
    pub milestone: Account<'info, Milestone>,

    #[account(mut)]
    pub employer: Signer<'info>,

    /// Employer USDC ATA (SPL Token v1)
    #[account(mut)]
    pub employer_ata: Account<'info, anchor_spl::token::TokenAccount>,

    /// Escrow ATA (owner = milestone PDA)
    #[account(mut)]
    pub escrow_ata: Account<'info, anchor_spl::token::TokenAccount>,

    pub token_program: Program<'info, anchor_spl::token::Token>,
    pub system_program: Program<'info, System>,
}