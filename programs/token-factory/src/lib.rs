use anchor_lang::prelude::*;

// mod instructions;
// mod utils;
mod access_controls;
mod states;
mod error;
// mod instructions;
// mod state;

declare_id!("An8QtC3DKmLtrvohttrDzvCPd8EanMzmnaK9SA4ayypW");

#[program]
pub mod token_factory {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
