use anchor_lang::prelude::*;
use anchor_spl::{
    metadata::{
        create_metadata_accounts_v3, CreateMetadataAccountsV3, Metadata as MetaplexMetadata,
    },
    token::{Mint, Token, TokenAccount},
};

declare_id!("move_registry111111111111111111111111111111111111");

#[program]
pub mod move_registry {
    use super::*;

    pub fn initialize_registry(ctx: Context<InitializeRegistry>) -> Result<()> {
        let registry = &mut ctx.accounts.registry;
        registry.authority = ctx.accounts.authority.key();
        registry.bump = ctx.bumps.registry;
        Ok(())
    }

    pub fn mint_move_nft(ctx: Context<MintMoveNft>, 
                        move_name: String, 
                        video_hash: String, 
                        royalty_percent: u8) -> Result<()> {
        require!(royalty_percent <= 100, MoveRegistryError::InvalidRoyaltyPercent);
        
        let move_data = &mut ctx.accounts.move_data;
        move_data.creator = ctx.accounts.creator.key();
        move_data.video_hash = video_hash;
        move_data.timestamp = Clock::get()?.unix_timestamp;
        move_data.move_name = move_name;
        move_data.royalty_percent = royalty_percent;
        move_data.verified = false;
        move_data.bump = ctx.bumps.move_data;

        // Transfer mint authority to creator for metadata update later
        let cpi_accounts = CreateMetadataAccountsV3 {
            metadata: ctx.accounts.metadata.to_account_info(),
            mint: ctx.accounts.move_mint.to_account_info(),
            mint_authority: ctx.accounts.creator.to_account_info(),
            payer: ctx.accounts.creator.to_account_info(),
            update_authority: ctx.accounts.creator.to_account_info(),
            system_program: ctx.accounts.system_program.to_account_info(),
            rent: ctx.accounts.rent.to_account_info(),
        };

        let cpi_context = CpiContext::new(
            ctx.accounts.token_metadata_program.to_account_info(),
            cpi_accounts,
        );

        create_metadata_accounts_v3(
            cpi_context,
            ctx.accounts.move_data.move_name.clone(),
            "Dance Move".to_string(),
            "DM".to_string(),
            None,
            10000, // 100% seller fee basis points
            true,
            false,
            None,
            None,
        )?;

        emit!(MoveMinted {
            move_mint: ctx.accounts.move_mint.key(),
            creator: ctx.accounts.creator.key(),
            move_name: move_data.move_name.clone(),
        });

        Ok(())
    }

    pub fn verify_move(ctx: Context<VerifyMove>) -> Result<()> {
        let registry = &ctx.accounts.registry;
        let move_data = &mut ctx.accounts.move_data;
        
        // Transfer verification fee to treasury
        let transfer_amount = 402; // x402-style payment
        **ctx.accounts.payer.try_borrow_mut_lamports()? -= transfer_amount;
        **ctx.accounts.treasury.try_borrow_mut_lamports()? += transfer_amount;

        move_data.verified = true;

        emit!(MoveVerified {
            move_mint: ctx.accounts.move_mint.key(),
            verifier: ctx.accounts.payer.key(),
        });

        Ok(())
    }

    pub fn use_move(ctx: Context<UseMove>, license_fee: u64) -> Result<()> {
        let move_data = &ctx.accounts.move_data;
        let royalty_amount = (license_fee as u128 * move_data.royalty_percent as u128 / 100) as u64;

        // Transfer royalty to creator
        **ctx.accounts.user.try_borrow_mut_lamports()? -= royalty_amount;
        **ctx.accounts.creator_ata.try_borrow_mut_lamports()? += royalty_amount;

        emit!(MoveUsed {
            move_mint: ctx.accounts.move_mint.key(),
            user: ctx.accounts.user.key(),
            license_fee,
            royalty_paid: royalty_amount,
        });

        Ok(())
    }
}

#[account]
#[derive(InitSpace)]
pub struct Registry {
    pub authority: Pubkey,
    pub bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct MoveData {
    pub creator: Pubkey,
    pub video_hash: String, // Max 64 chars
    pub timestamp: i64,
    pub move_name: String, // Max 32 chars
    pub royalty_percent: u8,
    pub verified: bool,
    pub bump: u8,
}

#[derive(Accounts)]
pub struct InitializeRegistry<'info> {
    #[account(
        init,
        payer = authority,
        space = 8 + Registry::INIT_SPACE,
        seeds = [b"registry"],
        bump
    )]
    pub registry: Account<'info, Registry>,
    #[account(mut)]
    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(move_name: String, video_hash: String)]
pub struct MintMoveNft<'info> {
    #[account(
        init,
        payer = creator,
        space = 8 + MoveData::INIT_SPACE,
        seeds = [b"move_data", move_mint.key().as_ref()],
        bump
    )]
    pub move_data: Account<'info, MoveData>,
    #[account(mut)]
    pub creator: Signer<'info>,
    /// CHECK: Metaplex metadata account
    #[account(mut)]
    pub metadata: AccountInfo<'info>,
    pub move_mint: Account<'info, Mint>,
    pub token_metadata_program: Program<'info, MetaplexMetadata>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

#[derive(Accounts)]
pub struct VerifyMove<'info> {
    #[account(
        mut,
        seeds = [b"move_data", move_mint.key().as_ref()],
        bump = move_data.bump
    )]
    pub move_data: Account<'info, MoveData>,
    #[account(
        mut,
        seeds = [b"treasury"],
        bump = treasury.bump
    )]
    pub treasury: Account<'info, Treasury>,
    #[account(mut)]
    pub payer: Signer<'info>,
    pub move_mint: Account<'info, Mint>,
    pub registry: Account<'info, Registry>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct UseMove<'info> {
    #[account(
        seeds = [b"move_data", move_mint.key().as_ref()],
        bump = move_data.bump
    )]
    pub move_data: Account<'info, MoveData>,
    #[account(
        mut,
        seeds = [b"treasury"],
        bump = treasury.bump
    )]
    pub treasury: Account<'info, Treasury>,
    #[account(mut)]
    pub user: Signer<'info>,
    /// CHECK: Creator's token account
    #[account(mut)]
    pub creator_ata: AccountInfo<'info>,
    pub move_mint: Account<'info, Mint>,
    pub system_program: Program<'info, System>,
}

#[account]
#[derive(InitSpace)]
pub struct Treasury {
    pub bump: u8,
}

#[event]
pub struct MoveMinted {
    pub move_mint: Pubkey,
    pub creator: Pubkey,
    pub move_name: String,
}

#[event]
pub struct MoveVerified {
    pub move_mint: Pubkey,
    pub verifier: Pubkey,
}

#[event]
pub struct MoveUsed {
    pub move_mint: Pubkey,
    pub user: Pubkey,
    pub license_fee: u64,
    pub royalty_paid: u64,
}

#[error_code]
pub enum MoveRegistryError {
    #[msg("Royalty percentage must be between 0 and 100")]
    InvalidRoyaltyPercent,
}