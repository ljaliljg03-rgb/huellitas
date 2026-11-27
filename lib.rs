use anchor_lang::prelude::*;
use anchor_lang::system_program::{transfer, Transfer};

// Solana Playground reemplaza este ID al compilar (Build)
declare_id!("11111111111111111111111111111111");

#[program]
pub mod ciber {
    use super::*;

    /// Cobra un ticket del ciber: transfiere SOL del cliente al negocio
    /// y registra el importe en pesos (en centavos).
    pub fn cobrar(ctx: Context<Cobrar>, lamports: u64, centavos_mxn: u64) -> Result<()> {
        require!(lamports > 0 && centavos_mxn > 0, ErrorCiber::MontoInvalido);

        transfer(
            CpiContext::new(
                ctx.accounts.system_program.to_account_info(),
                Transfer {
                    from: ctx.accounts.cliente.to_account_info(),
                    to: ctx.accounts.negocio.to_account_info(),
                },
            ),
            lamports,
        )?;

        emit!(TicketPagado {
            cliente: ctx.accounts.cliente.key(),
            negocio: ctx.accounts.negocio.key(),
            lamports,
            centavos_mxn,
        });
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Cobrar<'info> {
    #[account(mut)]
    pub cliente: Signer<'info>,
    #[account(mut)]
    pub negocio: SystemAccount<'info>,
    pub system_program: Program<'info, System>,
}

#[event]
pub struct TicketPagado {
    pub cliente: Pubkey,
    pub negocio: Pubkey,
    pub lamports: u64,
    pub centavos_mxn: u64,
}

#[error_code]
pub enum ErrorCiber {
    #[msg("El monto debe ser mayor a cero")]
    MontoInvalido,
}
