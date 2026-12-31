//! Tudo o que a auditoria registra. A lista é fechada: ela vai no contrato da API, e o site só
//! compila com uma frase para cada ação de empresa.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// O enum, a lista, a chave gravada no banco e a leitura dela, tudo de uma vez: assim não
/// discordam entre si.
macro_rules! actions {
    ($(#[$meta:meta])* $name:ident { $($variant:ident = $key:tt,)+ }) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, ToSchema)]
        pub enum $name {
            $(#[serde(rename = $key)] $variant,)+
        }

        impl $name {
            pub const ALL: &'static [Self] = &[$(Self::$variant,)+];

            pub const fn key(self) -> &'static str {
                match self {
                    $(Self::$variant => $key,)+
                }
            }

            pub fn parse(key: &str) -> Option<Self> {
                Self::ALL.iter().copied().find(|action| action.key() == key)
            }
        }
    };
}

/// As ações de empresa, cada uma com o assunto em que a tela a mostra.
macro_rules! tenant_actions {
    ($($variant:ident = $key:tt in $subject:ident,)+) => {
        actions! {
            /// O que uma pessoa faz numa empresa.
            TenantAction { $($variant = $key,)+ }
        }

        impl TenantAction {
            pub const fn subject(self) -> Subject {
                match self {
                    $(Self::$variant => Subject::$subject,)+
                }
            }
        }
    };
}

actions! {
    /// O que uma pessoa faz na própria conta. Nunca tem empresa.
    AccountAction {
        Signup = "auth.signup",
        Login = "auth.login",
        LoginFailed = "auth.login_failed",
        Logout = "auth.logout",
        PasswordReset = "auth.password_reset",
        PasswordChanged = "auth.password_changed",
        SessionRevoked = "auth.session_revoked",
    }
}

actions! {
    /// O que a administração do Moxeva faz. Fica numa trilha à parte, sem empresa. As três últimas
    /// têm também uma linha na trilha da empresa, que não diz quem fez.
    PlatformAction {
        AdminGranted = "platform.admin_granted",
        AdminRevoked = "platform.admin_revoked",
        Login = "platform.login",
        LoginFailed = "platform.login_failed",
        TenantViewed = "platform.tenant_viewed",
        PlanChanged = "platform.plan_changed",
        TenantSuspended = "platform.tenant_suspended",
        TenantReactivated = "platform.tenant_reactivated",
    }
}

tenant_actions! {
    TenantCreated = "tenant.created" in Company,
    TenantUpdated = "tenant.updated" in Company,
    ProfileUpdated = "tenant.profile_updated" in Company,
    LogoUpdated = "tenant.logo_updated" in Company,
    LogoRemoved = "tenant.logo_removed" in Company,
    PlanChanged = "subscription.changed" in Company,
    PlanChangeScheduled = "subscription.change_scheduled" in Company,
    PlanChangeCanceled = "subscription.change_canceled" in Company,
    // Só a administração do Moxeva grava estas três: o banco as recusa da API comum.
    PlanChangedByMoxeva = "platform.plan_changed" in Company,
    SuspendedByMoxeva = "platform.tenant_suspended" in Company,
    ReactivatedByMoxeva = "platform.tenant_reactivated" in Company,
    AccessDenied = "access.denied" in Team,
    InvitationCreated = "invitation.created" in Team,
    InvitationResent = "invitation.resent" in Team,
    InvitationRevoked = "invitation.revoked" in Team,
    InvitationAccepted = "invitation.accepted" in Team,
    MemberRoleChanged = "member.role_changed" in Team,
    MemberRemoved = "member.removed" in Team,
    MemberLeft = "member.left" in Team,
    CustomerCreated = "customer.created" in Customers,
    CustomerUpdated = "customer.updated" in Customers,
    CustomerArchived = "customer.archived" in Customers,
    CustomerRestored = "customer.restored" in Customers,
    CustomerDeleted = "customer.deleted" in Customers,
    ContactAdded = "customer.contact_added" in Customers,
    ContactUpdated = "customer.contact_updated" in Customers,
    ContactRemoved = "customer.contact_removed" in Customers,
    CatalogCreated = "catalog.created" in Catalog,
    CatalogUpdated = "catalog.updated" in Catalog,
    CatalogArchived = "catalog.archived" in Catalog,
    CatalogRestored = "catalog.restored" in Catalog,
    CatalogDeleted = "catalog.deleted" in Catalog,
    BudgetCreated = "budget.created" in Budgets,
    BudgetUpdated = "budget.updated" in Budgets,
    BudgetArchived = "budget.archived" in Budgets,
    BudgetRestored = "budget.restored" in Budgets,
    BudgetDeleted = "budget.deleted" in Budgets,
    BudgetExported = "budget.exported" in Budgets,
    ProposalCreated = "proposal.created" in Proposals,
    ProposalUpdated = "proposal.updated" in Proposals,
    ProposalDeleted = "proposal.deleted" in Proposals,
    ProposalSent = "proposal.sent" in Proposals,
    ProposalLinkReplaced = "proposal.link_replaced" in Proposals,
    ProposalCanceled = "proposal.canceled" in Proposals,
    ProposalAnswered = "proposal.answered" in Proposals,
    ProposalExported = "proposal.exported" in Proposals,
}

/// Assunto de uma ação de empresa.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum Subject {
    Company,
    /// Pessoas, convites e recusas de acesso.
    Team,
    Customers,
    Catalog,
    Budgets,
    Proposals,
}

impl Subject {
    /// As chaves das ações deste assunto.
    pub fn actions(self) -> Vec<String> {
        TenantAction::ALL
            .iter()
            .filter(|action| action.subject() == self)
            .map(|action| action.key().to_owned())
            .collect()
    }
}

/// O que a auditoria aceita gravar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AuditAction {
    Account(AccountAction),
    Tenant(TenantAction),
}

impl AuditAction {
    pub const fn key(self) -> &'static str {
        match self {
            Self::Account(action) => action.key(),
            Self::Tenant(action) => action.key(),
        }
    }
}

impl From<AccountAction> for AuditAction {
    fn from(action: AccountAction) -> Self {
        Self::Account(action)
    }
}

impl From<TenantAction> for AuditAction {
    fn from(action: TenantAction) -> Self {
        Self::Tenant(action)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::{collections::HashSet, fs, path::Path};

    use super::*;

    /// Por extenso: estas chaves já estão gravadas em bancos, e mudar uma esconderia o passado.
    const STORED: [&str; 58] = [
        "auth.signup",
        "auth.login",
        "auth.login_failed",
        "auth.logout",
        "auth.password_reset",
        "auth.password_changed",
        "auth.session_revoked",
        "tenant.created",
        "tenant.updated",
        "tenant.profile_updated",
        "tenant.logo_updated",
        "tenant.logo_removed",
        "subscription.changed",
        "subscription.change_scheduled",
        "subscription.change_canceled",
        "access.denied",
        "invitation.created",
        "invitation.resent",
        "invitation.revoked",
        "invitation.accepted",
        "member.role_changed",
        "member.removed",
        "member.left",
        "customer.created",
        "customer.updated",
        "customer.archived",
        "customer.restored",
        "customer.deleted",
        "customer.contact_added",
        "customer.contact_updated",
        "customer.contact_removed",
        "catalog.created",
        "catalog.updated",
        "catalog.archived",
        "catalog.restored",
        "catalog.deleted",
        "budget.created",
        "budget.updated",
        "budget.archived",
        "budget.restored",
        "budget.deleted",
        "budget.exported",
        "proposal.created",
        "proposal.updated",
        "proposal.deleted",
        "proposal.sent",
        "proposal.link_replaced",
        "proposal.canceled",
        "proposal.answered",
        "proposal.exported",
        "platform.admin_granted",
        "platform.admin_revoked",
        "platform.login",
        "platform.login_failed",
        "platform.tenant_viewed",
        "platform.plan_changed",
        "platform.tenant_suspended",
        "platform.tenant_reactivated",
    ];
    /// As que a empresa também vê, na trilha dela.
    const SHARED: [&str; 3] = [
        "platform.plan_changed",
        "platform.tenant_suspended",
        "platform.tenant_reactivated",
    ];

    #[test]
    fn chaves_como_no_banco() {
        let account = AccountAction::ALL.iter().map(|action| action.key());
        let (shared, tenant): (Vec<_>, Vec<_>) = TenantAction::ALL
            .iter()
            .map(|action| action.key())
            .partition(|key| key.starts_with("platform."));
        let platform = PlatformAction::ALL.iter().map(|action| action.key());
        let all: Vec<_> = account.chain(tenant).chain(platform).collect();
        assert_eq!(all, STORED);
        assert_eq!(shared, SHARED);
    }

    #[test]
    fn chaves_sem_repeticao() {
        assert_eq!(STORED.iter().collect::<HashSet<_>>().len(), STORED.len());
        for action in TenantAction::ALL {
            assert_eq!(TenantAction::parse(action.key()), Some(*action));
            assert_eq!(serde_json::to_value(action).unwrap(), action.key());
        }
        for action in AccountAction::ALL {
            assert_eq!(AccountAction::parse(action.key()), Some(*action));
            assert_eq!(TenantAction::parse(action.key()), None);
        }
        for action in PlatformAction::ALL {
            assert_eq!(PlatformAction::parse(action.key()), Some(*action));
            assert_eq!(
                TenantAction::parse(action.key()).is_some(),
                SHARED.contains(&action.key())
            );
        }
    }

    #[test]
    fn todo_assunto_tem_acoes() {
        let subjects = [
            Subject::Company,
            Subject::Team,
            Subject::Customers,
            Subject::Catalog,
            Subject::Budgets,
            Subject::Proposals,
        ];
        let lists = subjects.map(Subject::actions);
        assert_eq!(lists.each_ref().map(Vec::len), [11, 8, 8, 5, 6, 8]);
        assert_eq!(
            lists.iter().flatten().collect::<HashSet<_>>().len(),
            TenantAction::ALL.len()
        );
    }

    /// Um `INSERT` em outro lugar escaparia da lista.
    #[test]
    fn so_um_lugar_grava_a_auditoria() {
        fn walk(folder: &Path, found: &mut Vec<String>) {
            for entry in fs::read_dir(folder).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    walk(&path, found);
                } else {
                    let text = fs::read_to_string(&path).unwrap();
                    if text.contains(concat!("INSERT INTO ", "audit_logs")) {
                        found.push(path.file_name().unwrap().to_string_lossy().into_owned());
                    }
                }
            }
        }
        let mut found = Vec::new();
        walk(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
            &mut found,
        );
        assert_eq!(found, ["audit.rs"]);
    }
}
