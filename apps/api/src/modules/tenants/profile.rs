//! Dados da empresa que o cliente vê nas propostas: razão social, documento, contato e condições.

use serde::{Deserialize, Serialize};
use serde_json::json;
use utoipa::ToSchema;
use validator::Validate;

use super::{
    access::{Authorized, TenantUpdate},
    context::TenantTx,
};
use crate::{
    app::AppState,
    shared::{
        address::{self, Address},
        audit::{self, AuditEvent, TenantAction, changed_fields},
        error::AppError,
        tax_id,
        validation::{self, long_text, multiline, optional, optional_email, short_text},
    },
};

/// Dados da empresa nas propostas. Nenhum é obrigatório, mas todo campo precisa ser enviado: `null`
/// ou vazio diz que ele não tem valor.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize, Validate, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct TenantProfile {
    /// Razão social.
    #[serde(deserialize_with = "optional")]
    #[validate(custom(function = "short_text::<120>"))]
    #[schema(required, nullable, max_length = 120)]
    pub legal_name: Option<String>,
    /// CPF ou CNPJ, com ou sem pontuação. Volta só com letras e números.
    #[serde(deserialize_with = "tax_id::optional")]
    #[validate(custom(function = "tax_id::valid"))]
    #[schema(required, nullable)]
    pub document: Option<String>,
    #[serde(deserialize_with = "optional_email")]
    #[validate(custom(function = "validation::email"))]
    #[schema(required, nullable, max_length = 254)]
    pub email: Option<String>,
    /// Como a pessoa escreve, até com ramal. Pelo menos 8 números.
    #[serde(deserialize_with = "optional")]
    #[validate(custom(function = "validation::phone"))]
    #[schema(required, nullable, max_length = 30)]
    pub phone: Option<String>,
    #[serde(deserialize_with = "address::optional")]
    #[validate(nested)]
    #[schema(required, nullable)]
    pub address: Option<Address>,
    /// Condições com que toda proposta nova começa.
    #[serde(deserialize_with = "multiline")]
    #[validate(custom(function = "long_text::<10000>"))]
    #[schema(required, nullable, max_length = 10000)]
    pub proposal_terms: Option<String>,
}

impl TenantProfile {
    fn changed_from(&self, before: &Self) -> Vec<&'static str> {
        changed_fields([
            ("legal_name", self.legal_name != before.legal_name),
            ("document", self.document != before.document),
            ("email", self.email != before.email),
            ("phone", self.phone != before.phone),
            ("address", self.address != before.address),
            (
                "proposal_terms",
                self.proposal_terms != before.proposal_terms,
            ),
        ])
    }
}

/// A empresa como aparece numa proposta.
#[derive(Clone, Debug)]
pub struct Company {
    pub name: String,
    pub profile: TenantProfile,
}

pub async fn read(tx: &mut TenantTx) -> Result<TenantProfile, AppError> {
    Ok(company(tx).await?.profile)
}

pub async fn company(tx: &mut TenantTx) -> Result<Company, AppError> {
    let tenant_id = tx.tenant_id();
    let row = sqlx::query!(
        r#"SELECT name, legal_name, document, email::text AS email, phone, address::text AS address,
                  proposal_terms
           FROM tenants WHERE id = $1"#,
        tenant_id,
    )
    .fetch_one(tx.conn())
    .await?;
    let address = row
        .address
        .as_deref()
        .map(serde_json::from_str)
        .transpose()
        .map_err(|_| AppError::Internal("endereço da empresa ilegível no banco"))?;
    Ok(Company {
        name: row.name,
        profile: TenantProfile {
            legal_name: row.legal_name,
            document: row.document,
            email: row.email,
            phone: row.phone,
            address,
            proposal_terms: row.proposal_terms,
        },
    })
}

/// Vale a última gravação: são dados que quase nunca mudam, e raramente por duas pessoas juntas.
pub(super) async fn save(
    state: &AppState,
    access: &Authorized<TenantUpdate>,
    profile: &TenantProfile,
) -> Result<(), AppError> {
    let mut tx = access.begin(&state.db).await?;
    // Presa antes de comparar, para a auditoria dizer o que esta gravação mudou de verdade.
    let tenant_id = tx.tenant_id();
    sqlx::query!(
        "SELECT id FROM tenants WHERE id = $1 FOR NO KEY UPDATE",
        tenant_id
    )
    .fetch_one(tx.conn())
    .await?;
    let changed = profile.changed_from(&read(&mut tx).await?);
    if changed.is_empty() {
        return Ok(());
    }
    update(&mut tx, profile).await?;
    let event = AuditEvent {
        action: TenantAction::ProfileUpdated.into(),
        actor: Some(tx.user_id()),
        entity: Some(("tenant", tenant_id)),
        changes: Some(json!({ "fields": changed })),
    };
    audit::record(tx.conn(), &state.settings, &access.session.context, event).await?;
    tx.commit().await
}

async fn update(tx: &mut TenantTx, profile: &TenantProfile) -> Result<(), AppError> {
    let tenant_id = tx.tenant_id();
    let address = profile
        .address
        .as_ref()
        .map(serde_json::to_string)
        .transpose()
        .map_err(|_| AppError::Internal("endereço que não vira JSON"))?;
    sqlx::query!(
        "UPDATE tenants
         SET legal_name = $2, document = $3, email = $4::text::citext, phone = $5,
             address = $6::text::jsonb, proposal_terms = $7
         WHERE id = $1",
        tenant_id,
        profile.legal_name.as_deref(),
        profile.document.as_deref(),
        profile.email.as_deref(),
        profile.phone.as_deref(),
        address,
        profile.proposal_terms.as_deref(),
    )
    .execute(tx.conn())
    .await?;
    Ok(())
}
