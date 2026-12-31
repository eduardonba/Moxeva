//! Empresas: quem participa, o que cada função permite e o isolamento dos dados.

pub mod access;
mod context;
mod dto;
pub mod logo;
pub mod profile;
mod proposal_link;
mod repo;
mod role;
mod routes;
mod service;
pub(crate) mod slug;
mod suspension;

pub use context::{
    InvitationDetails, Membership, OpenInvitation, TenantContext, TenantTx, TokenTx, UserTx,
};
pub use dto::TenantSummary;
pub use proposal_link::{LinkedProposal, ProposalLinkTx, Trace};
pub(crate) use repo::insert_membership;
pub use role::{Permission, Role};
pub use routes::router;
pub use service::{found, of_person};
pub use suspension::{Suspension, SuspensionReason};
