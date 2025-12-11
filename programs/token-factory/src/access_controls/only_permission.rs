use anchor_lang::prelude::*;

use crate::states::AccessControl;

pub fn only_permission(ctx: &AccountLoader<AccessControl>, permission: u128) -> Result<()> {
    ctx.load()?.check_permission(permission)?;
    Ok(())
}