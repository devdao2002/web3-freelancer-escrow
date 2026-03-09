use anchor_lang::prelude::*;
use anchor_spl::token::{self, Transfer};

use crate::{
    contexts::CancelMilestone,
    state::MilestoneStatus,
    errors::EscrowError,
};

pub fn handler(ctx: Context<CancelMilestone>) -> Result<()> {
    let milestone = &mut ctx.accounts.milestone;

    // Check timeout
    let now = Clock::get()?.unix_timestamp;
    require!(
        now > milestone.deadline,
        EscrowError::DeadlineNotReached
    );

    // Recompute PDA bump (no seeds constraint in context)
    let (_, bump) = Pubkey::find_program_address(
        &[
            b"milestone",
            ctx.accounts.job.key().as_ref(),
            &[milestone.index],
        ],
        ctx.program_id,
    );

    // PDA signer seeds (INLINE)
    let seeds: &[&[u8]] = &[
        b"milestone",
        milestone.job.as_ref(),
        &[milestone.index],
        &[bump],
    ];

    let signer: &[&[&[u8]]] = &[seeds];

    // Refund employer
    token::transfer(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            Transfer {
                from: ctx.accounts.escrow_ata.to_account_info(),
                to: ctx.accounts.employer_ata.to_account_info(),
                authority: milestone.to_account_info(),
            },
            signer,
        ),
        milestone.amount,
    )?;

    // Update state
    milestone.status = MilestoneStatus::Refunded;

    Ok(())
}