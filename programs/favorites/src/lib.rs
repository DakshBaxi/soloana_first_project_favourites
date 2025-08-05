// :: is similar .
use anchor_lang::prelude::*;

declare_id!("2iErzG5QbKH6wszEkW1Fxh5cwLCFYykrWwzAXf7ELgYa");

pub const  ANCHOR_DISCRIMINATOR_SIZE:usize =8;

#[program] // solana program
pub mod favorites{
    use super::*;
    // creating a function
    pub fn set_favorites(
        context:Context<SetFavorites>,
        number:u64,
        color:String,
        hobbies:Vec<String>
        )-> Result<()>{
        msg!("Greeting from {}", context.program_id);
        let user_pub_key = context.accounts.user.key();
        msg!("User :{}",user_pub_key);
        context.accounts.favourites.set_inner(
    Favorites{
                number,
                color,
                hobbies
            }
        );  
        Ok(())
    }
}

// similar to interface in ts
#[account]
#[derive(InitSpace)]
pub struct Favorites{
    pub number : u64,
    #[max_len(50)]
    pub color  : String,
    #[max_len(5,50)]
    pub hobbies :  Vec<String>
}
// Instruction context structs (pub struct Xxx<'info>)	
#[derive(Accounts)]
pub struct SetFavorites<'info>{
        #[account(mut)]
        pub user: Signer<'info>, 
        #[account(
            init_if_needed,
            payer = user,
            space = ANCHOR_DISCRIMINATOR_SIZE + Favorites::INIT_SPACE,
            seeds = [b"favourites",user.key().as_ref()],
            bump
        )]
        pub favourites : Account<'info,Favorites>,
        pub system_program:Program<'info,System>
}