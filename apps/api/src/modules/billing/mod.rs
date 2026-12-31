//! Plano da empresa: qual vale, quanto dele já foi usado e a troca. Nada é cobrado.

mod dto;
mod limits;
mod repo;
mod routes;
mod service;

pub use dto::{NextPlan, Plan, PlanRequest, Usage};
pub use limits::{require_room, require_seat};
pub use repo::plans;
pub use routes::router;
pub use service::unknown_plan;
