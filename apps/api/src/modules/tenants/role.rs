//! Funções e permissões. As chaves são as das tabelas `roles` e `permissions`, e o teste
//! `catalogo_bate_com_o_codigo` compara os dois lados.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::shared::error::AppError;

/// Função de uma pessoa numa empresa.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Owner,
    Admin,
    Sales,
    Viewer,
}

impl Role {
    pub const ALL: [Self; 4] = [Self::Owner, Self::Admin, Self::Sales, Self::Viewer];

    pub const fn key(self) -> &'static str {
        match self {
            Self::Owner => "owner",
            Self::Admin => "admin",
            Self::Sales => "sales",
            Self::Viewer => "viewer",
        }
    }

    /// Nome mostrado às pessoas, o mesmo da tabela `roles`.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Owner => "Dono",
            Self::Admin => "Administrador",
            Self::Sales => "Vendas",
            Self::Viewer => "Leitura",
        }
    }

    pub fn parse(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|role| role.key() == key)
    }

    /// Para uma chave lida do banco, onde só cabem as do catálogo.
    pub(crate) fn from_catalog(key: &str) -> Result<Self, AppError> {
        Self::parse(key).ok_or(AppError::Internal("função desconhecida no banco"))
    }
}

/// O que uma função permite fazer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, ToSchema)]
pub enum Permission {
    #[serde(rename = "tenant.update")]
    TenantUpdate,
    #[serde(rename = "members.read")]
    MembersRead,
    #[serde(rename = "members.manage")]
    MembersManage,
    #[serde(rename = "owners.manage")]
    OwnersManage,
    #[serde(rename = "customers.write")]
    CustomersWrite,
    #[serde(rename = "catalog.write")]
    CatalogWrite,
    #[serde(rename = "budgets.write")]
    BudgetsWrite,
    #[serde(rename = "proposals.write")]
    ProposalsWrite,
    #[serde(rename = "audit.read")]
    AuditRead,
    #[serde(rename = "billing.manage")]
    BillingManage,
}

impl Permission {
    pub const ALL: [Self; 10] = [
        Self::TenantUpdate,
        Self::MembersRead,
        Self::MembersManage,
        Self::OwnersManage,
        Self::CustomersWrite,
        Self::CatalogWrite,
        Self::BudgetsWrite,
        Self::ProposalsWrite,
        Self::AuditRead,
        Self::BillingManage,
    ];

    pub const fn key(self) -> &'static str {
        match self {
            Self::TenantUpdate => "tenant.update",
            Self::MembersRead => "members.read",
            Self::MembersManage => "members.manage",
            Self::OwnersManage => "owners.manage",
            Self::CustomersWrite => "customers.write",
            Self::CatalogWrite => "catalog.write",
            Self::BudgetsWrite => "budgets.write",
            Self::ProposalsWrite => "proposals.write",
            Self::AuditRead => "audit.read",
            Self::BillingManage => "billing.manage",
        }
    }

    pub fn parse(key: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|permission| permission.key() == key)
    }
}
