use anchor_lang::prelude::*;
use anchor_spl::token::{self, Transfer};

use crate::{
    contexts::ApproveMilestone,
    helpers::math::platform_fee,
    state::MilestoneStatus,
    errors::EscrowError,
};

pub fn handler(ctx: Context<ApproveMilestone>) -> Result<()> {
    let milestone = &mut ctx.accounts.milestone;

    // Validate state
    require!(
        milestone.status == MilestoneStatus::Funded,
        EscrowError::InvalidStatus
    );

    // Calculate fee & payout
    let (fee, payout) = platform_fee(milestone.amount);

    // PDA signer seeds (INLINE — lifetime safe)
    let bump = ctx.bumps.milestone;
    let seeds: &[&[u8]] = &[
        b"milestone",
        milestone.job.as_ref(),
        &[milestone.index],
        &[bump],
    ];

    let signer: &[&[&[u8]]] = &[seeds];

    // Transfer platform fee
    token::transfer(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            Transfer {
                from: ctx.accounts.escrow_ata.to_account_info(),
                to: ctx.accounts.platform_ata.to_account_info(),
                authority: milestone.to_account_info(),
            },
            signer,
        ),
        fee,
    )?;

    // Transfer payout to freelancer
    token::transfer(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            Transfer {
                from: ctx.accounts.escrow_ata.to_account_info(),
                to: ctx.accounts.freelancer_ata.to_account_info(),
                authority: milestone.to_account_info(),
            },
            signer,
        ),
        payout,
    )?;

    // Update state
    milestone.status = MilestoneStatus::Released;

    Ok(())
}