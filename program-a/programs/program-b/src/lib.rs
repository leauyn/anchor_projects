use anchor_lang::prelude::*;

declare_id!("5t2gZivzb8ZmyUmiWr5oRvSVDbi4r79pMRDczMLUcFaN");

#[program]
pub mod program_b {
    use super::*;

    pub fn initialize(_ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from program B");
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    pub pda_account: Signer<'info>,
}
