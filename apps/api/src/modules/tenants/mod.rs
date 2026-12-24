//! Empresas: quem participa, o que cada função permite e o isolamento dos dados.

mod context;
mod role;

pub use context::{Membership, TenantContext, TenantTx, UserTx};
pub use role::{Permission, Role};
