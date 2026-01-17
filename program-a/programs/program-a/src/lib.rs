use anchor_lang::prelude::*;
use program_b::program::ProgramB;

declare_id!("4EUFfVVwGD7HM7F4ogFp879KTnh79faaedgR1ZC7FPEK");

#[program]
pub mod program_a {
    use super::*;

    pub fn initialize(_ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from program A");
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(
        mut,
        seeds = [b:"ackee", singer.key().as_ref()],
        bump,
    )]
    pub pda_account: AccountInfo<'info>,
    #[account(mut)]
    pub singer: Singer<'info>,
    pub system_program: Program<'info, System>,
    pub program_b: Program<'info, ProgramB>,
}
