use anchor_lang::prelude::*;

declare_id!("G9vH8c5KTzYKeUTN9WKht15cBhwmwhzHCNKS92nTv5az");


mod state;
mod instructions;


use state::*;
use instructions::*;


#[program]
pub mod anchor_qudrant_funding_26 {
     use super::*;

    pub fn init_dao(ctx: Context<InitDao>, name: String) -> Result<()> {
        instructions::init_dao(ctx, name)
    }

    pub fn init_proposal(ctx: Context<InitProposalContext>, metadata: String) -> Result<()> {
        instructions::init_proposal(ctx, metadata)
    }

    pub fn cast_vote(ctx: Context<CastVotes>, vote_type: u8) -> Result<()> {
        instructions::cast_vote(ctx, vote_type)
    }

}

