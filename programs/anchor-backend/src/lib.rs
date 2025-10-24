use anchor_lang::prelude::*;

declare_id!("GvdTzJj5RBtNerqwr2XZXu2jx77CjJSxVUtg7Mg3fqGe");

#[program]
pub mod anchor_backend {
    use super::*;

    pub fn initialize(_ctx: Context<Initialize>) -> Result<()> {
        Ok(())
    }

    pub fn store_game_metadata(
        ctx: Context<StoreGameMetadata>,
        name: String,
        upload_date: String,
        file_count: u32,
        total_size: u64,
        engine: String,
        ipfs_cid: String,
        playable_url: String,
    ) -> Result<()> {
        let metadata_account = &mut ctx.accounts.metadata_account;

        metadata_account.name = name;
        metadata_account.upload_date = upload_date;
        metadata_account.file_count = file_count;
        metadata_account.total_size = total_size;
        metadata_account.engine = engine;
        metadata_account.ipfs_cid = ipfs_cid;
        metadata_account.playable_url = playable_url;
        metadata_account.authority = ctx.accounts.authority.key();
        metadata_account.bump = ctx.bumps.metadata_account;

        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}

#[derive(Accounts)]
#[instruction(
    name: String,
    upload_date: String,
    file_count: u32,
    total_size: u64,
    engine: String,
    ipfs_cid: String,
    playable_url: String
)]
pub struct StoreGameMetadata<'info> {
    #[account(
        init_if_needed,
        payer = authority,
        space = 8  // discriminator
            + 4 + 50  // name: String (max 50 chars)
            + 4 + 30  // upload_date: String (max 30 chars)
            + 4       // file_count: u32
            + 8       // total_size: u64
            + 4 + 20  // engine: String (max 20 chars)
            + 4 + 100 // ipfs_cid: String (max 100 chars)
            + 4 + 200 // playable_url: String (max 200 chars)
            + 32      // authority: Pubkey
            + 1,      // bump: u8
        seeds = [b"game_metadata", authority.key().as_ref()],
        bump
    )]
    pub metadata_account: Account<'info, GameMetadataAccount>,

    #[account(mut)]
    pub authority: Signer<'info>,
    
    pub system_program: Program<'info, System>,
}

#[account]
#[derive(Default)]
pub struct GameMetadataAccount {
    pub name: String,          // Game name
    pub upload_date: String,   // ISO date string
    pub file_count: u32,      // Number of files
    pub total_size: u64,      // Total size in bytes
    pub engine: String,       // Game engine (e.g., "Godot")
    pub ipfs_cid: String,     // IPFS content identifier
    pub playable_url: String, // Playable game URL
    pub authority: Pubkey,    // Creator's wallet address
    pub bump: u8,            // PDA bump
}

