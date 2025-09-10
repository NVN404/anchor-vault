use anchor_lang::prelude::*;
use anchor_lang::system_program::{transfer, Transfer};

declare_id!("22222222222222222222222222222222222222222222");

#[program]
pub mod blueshift_anchor_vault {
    use super::*;

    pub fn deposit(ctx: Context<VaultAction>, amount: u64) -> Result<()> {
        // here context is like it imports all; the account defined in the vault action
        require_eq!(
            ctx.accounts.vault.lamports(),
            0,
            VaultError::VaultAlreadyExists
        );
        require_gt!(
            amount,
            Rent::get()?.minimum_balance(0),
            VaultError::InvalidAmount
        );

        transfer(
            CpiContext::new(
                ctx.accounts.system_program.to_account_info(),
                Transfer {
                    from: ctx.accounts.signer.to_account_info(),
                    to: ctx.accounts.vault.to_account_info(),
                },
            ),
            amount,
        )?;
        Ok(())
    }

    
    pub fn withdraw(ctx: Context<VaultAction>) -> Result<()> {
        let signer_key = ctx.accounts.signer.key();
    let signer_seeds = &[b"vault",signer_key.as_ref(),&[ctx.bumps.vault]];
        require_gt!(ctx.accounts.vault.lamports(), 0, VaultError::InvalidAmount);
        transfer(
            CpiContext::new_with_signer(
                ctx.accounts.system_program.to_account_info(),
                Transfer{
                    from : ctx.accounts.vault.to_account_info(),
                    to : ctx.accounts.signer.to_account_info(),
                },
                &[&signer_seeds[..]]
            ),
            ctx.accounts.vault.lamports()
        )?;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct VaultAction<'a> {
    #[account(mut)]
    pub signer: Signer<'a>,
    #[account(
        mut,
        seeds = [b"vault", signer.key().as_ref()],
        bump,
    )]
    pub vault: SystemAccount<'a>,
    pub system_program: Program<'a, System>,
}
#[error_code]
pub enum VaultError {
    #[msg("vault already exists")]
    VaultAlreadyExists,
    #[msg("Invalid amount ra ")]
    InvalidAmount,
}


// notes for me  , there is no lifetime for instructions only for structs
// context is like we are importing all we have defined in the struct
// signer seeds are byte slices of "vault" string , pub key and vault bump
// system accounts are controlled by systemprogram
// in onchian data is stored in states 
