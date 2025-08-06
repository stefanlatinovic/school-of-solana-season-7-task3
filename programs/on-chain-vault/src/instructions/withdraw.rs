//-------------------------------------------------------------------------------
///
/// TASK: Implement the withdraw functionality for the on-chain vault
/// 
/// Requirements:
/// - Verify that the vault is not locked
/// - Verify that the vault has enough balance to withdraw
/// - Transfer lamports from vault to vault authority
/// - Emit a withdraw event after successful transfer
/// 
///-------------------------------------------------------------------------------

use anchor_lang::prelude::*;
use crate::state::Vault;
use crate::errors::VaultError;
use crate::events::WithdrawEvent;

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut)]
    pub vault_authority: Signer<'info>,
    #[account(
        mut,
        seeds = [b"vault", vault_authority.key().as_ref()],
        bump
    )]
    pub vault: Account<'info, Vault>,
    pub system_program: Program<'info, System>,
}

pub fn _withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
    let vault = &ctx.accounts.vault;

    // Check if vault is locked
    require!(!vault.locked, VaultError::VaultLocked);
    // Check if vault has enough balance
    require!(vault.get_lamports() >= amount, VaultError::InsufficientBalance);

    // Transfer lamports from vault to vault authority
    require!(vault.sub_lamports(amount).is_ok(), VaultError::Overflow);
    require!(ctx.accounts.vault_authority.add_lamports(amount).is_ok(), VaultError::Overflow);

    // Emit withdraw event
    emit!(WithdrawEvent {
        amount: amount,
        vault_authority: vault.vault_authority.key(),
        vault: vault.key(),
    });

    Ok(())
}