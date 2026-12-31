use utoipa::OpenApi;
use utoipa_axum::router::OpenApiRouter;

use crate::{app::AppState, modules, shared};

#[derive(OpenApi)]
#[openapi(
    info(
        title = "API de gestão comercial",
        description = "API REST da plataforma de gestão comercial. Contrato gerado a partir do código (utoipa).",
        license(name = "Proprietária: todos os direitos reservados")
    ),
    // Só aparecem em consultas, e por isso não entram sozinhos.
    components(schemas(
        modules::budgets::BudgetFilter,
        modules::dashboard::Period,
        modules::platform::TenantState,
        modules::proposals::ProposalFilter,
        shared::audit::Subject
    )),
    tags(
        (name = "health", description = "Verificações de saúde"),
        (name = "auth", description = "Cadastro, entrada, saída e recuperação de senha"),
        (name = "me", description = "Conta e dispositivos da pessoa conectada"),
        (name = "tenants", description = "Empresas de que a pessoa participa"),
        (name = "billing", description = "Plano da empresa, uso e troca. Nada é cobrado"),
        (name = "members", description = "Pessoas da empresa e as funções delas"),
        (name = "invitations", description = "Convites por e-mail"),
        (name = "customers", description = "Clientes e os contatos deles"),
        (name = "catalog", description = "Produtos e serviços, com preço"),
        (name = "budgets", description = "Orçamentos, com itens, descontos e histórico"),
        (name = "proposals", description = "Propostas enviadas ao cliente por link"),
        (name = "dashboard", description = "Indicadores, gráfico e atividades da empresa"),
        (name = "audit", description = "O que foi feito na empresa no último ano"),
        (name = "platform", description = "Administração do Moxeva. Para quem não administra, nada aqui existe")
    )
)]
pub struct ApiDoc;

/// Todas as rotas documentadas da API. Fonte única para o servidor e para a especificação.
pub fn api_router() -> OpenApiRouter<AppState> {
    OpenApiRouter::with_openapi(ApiDoc::openapi())
        .merge(modules::health::router())
        .merge(modules::auth::router())
        .merge(modules::users::router())
        .merge(modules::tenants::router())
        .merge(modules::billing::router())
        .merge(modules::members::router())
        .merge(modules::invitations::router())
        .merge(modules::customers::router())
        .merge(modules::catalog::router())
        .merge(modules::budgets::router())
        .merge(modules::proposals::router())
        .merge(modules::dashboard::router())
        .merge(modules::audit::router())
        .merge(modules::platform::router())
}

/// Especificação OpenAPI completa, sem precisar de banco nem de estado.
pub fn spec() -> utoipa::openapi::OpenApi {
    let (_, spec) = api_router().split_for_parts();
    spec
}
