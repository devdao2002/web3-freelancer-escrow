use anchor_lang::prelude::*;
use anchor_spl::token::{self, Transfer};
use crate::contexts::FundMilestone;
use crate::state::MilestoneStatus;

pub fn handler(
    ctx: Context<FundMilestone>,
    index: u8,
    amount: u64,
    deadline: i64,
) -> Result<()> {
    let m = &mut ctx.accounts.milestone;
    m.job = ctx.accounts.job.key();
    m.index = index;
    m.amount = amount;
    m.deadline = deadline;
    m.status = MilestoneStatus::Funded;

    token::transfer(
        CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            Transfer {
                from: ctx.accounts.employer_ata.to_account_info(),
                to: ctx.accounts.escrow_ata.to_account_info(),
                authority: ctx.accounts.employer.to_account_info(),
            },
        ),
        amount,
    )?;

    Ok(())
}