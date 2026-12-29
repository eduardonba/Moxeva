//! O lado do cliente, que só tem o link. Tudo o que ele lê sai da proposta congelada, campo a
//! campo: nem identificadores, nem observações, nem o que a equipe escreveu sobre a resposta.

use uuid::Uuid;

use super::{
    document::{ProposalDocument, StoredDocument},
    dto::{AnswerRequest, PublicAnswer, PublicProposal, PublicState},
    sheet::{self, Signer},
    state::{Decision, ProposalState},
};
use crate::{
    app::AppState,
    modules::{
        auth::access::Visitor,
        tenants::{LinkedProposal, ProposalLinkTx, Trace, UserTx},
    },
    shared::{
        background::deliver,
        error::AppError,
        mail::templates,
        rate_limit::{PDF_IP, PROPOSAL_ANSWER},
        request::RequestContext,
        secret::Secret,
        token::Token,
    },
};

/// Só mostra. Quem conta a visita é [`viewed`], que a página chama quando alguém a lê de verdade.
pub async fn open(
    state: &AppState,
    visitor: &Visitor,
    token: &Secret,
) -> Result<PublicProposal, AppError> {
    let (tx, member) = visit(state, visitor, &parse(token)?).await?;
    shown(tx.proposal(), member)
}

/// Quem é da empresa pode conferir o link sem parecer que o cliente já viu.
pub async fn viewed(state: &AppState, visitor: &Visitor, token: &Secret) -> Result<(), AppError> {
    let (tx, member) = visit(state, visitor, &parse(token)?).await?;
    if member {
        return Ok(());
    }
    let trace = Trace::of(&state.settings, &visitor.context)?;
    tx.mark_viewed(&trace).await
}

pub async fn answer(
    state: &AppState,
    visitor: &Visitor,
    input: AnswerRequest,
) -> Result<PublicProposal, AppError> {
    let token = parse(&input.token)?;
    let (tx, member) = visit(state, visitor, &token).await?;
    if member {
        return Err(AppError::MemberView);
    }
    // Conta só depois de o link existir: quem inventa links não gasta a vez de nenhum.
    let link: String = token.hash().iter().map(|b| format!("{b:02x}")).collect();
    state.limiter.hit(&PROPOSAL_ANSWER, &link, "")?;
    let trace = Trace::of(&state.settings, &visitor.context)?;
    let answered = tx
        .answer(input.decision, &input.name, input.note.as_deref(), &trace)
        .await?;
    let Some(proposal) = answered else {
        return Err(why_closed(state, &token).await?);
    };
    notify(state, &proposal, input.decision);
    shown(&proposal, false)
}

/// O nome do arquivo e o PDF. Vencida, a proposta não tem documento, e o link não vale para isto.
pub async fn pdf(
    state: &AppState,
    request: &RequestContext,
    token: &Secret,
) -> Result<(String, Vec<u8>), AppError> {
    let mut tx = begin(state, &parse(token)?).await?;
    let document = document(tx.proposal())?.ok_or(AppError::InvalidLink)?;
    state.limiter.hit(&PDF_IP, &request.rate_key(), "")?;
    let (closed_on, logo) = (tx.closed_on().await?, tx.logo().await?);
    let proposal = tx.proposal();
    let by = match &proposal.decision_name {
        Some(name) => Signer::Client(name),
        None => Signer::Company(&proposal.company),
    };
    let notice = sheet::notice(proposal.state, closed_on, Some(by));
    // Devolve a conexão antes de gerar.
    drop(tx);
    let bytes = state
        .pdf
        .render(sheet::proposal(&document, notice, logo))
        .await?;
    Ok((sheet::proposal_file(&document), bytes))
}

/// Sem logo, a resposta é a mesma de um link que não vale.
pub async fn logo(state: &AppState, token: &Secret) -> Result<Vec<u8>, AppError> {
    let mut tx = begin(state, &parse(token)?).await?;
    tx.logo().await?.ok_or(AppError::InvalidLink)
}

/// Um token malformado é como um que não existe.
fn parse(token: &Secret) -> Result<Token, AppError> {
    Token::parse(token.expose()).ok_or(AppError::InvalidLink)
}

async fn begin(state: &AppState, token: &Token) -> Result<ProposalLinkTx, AppError> {
    ProposalLinkTx::begin(&state.db, token)
        .await?
        .ok_or(AppError::InvalidLink)
}

/// Abre o link e diz se quem o abriu é da empresa. Usa uma conexão de cada vez: pedir a segunda
/// com a primeira na mão travaria a API se todos fizessem isso juntos.
async fn visit(
    state: &AppState,
    visitor: &Visitor,
    token: &Token,
) -> Result<(ProposalLinkTx, bool), AppError> {
    let tx = begin(state, token).await?;
    let Some(user_id) = visitor.user_id else {
        return Ok((tx, false));
    };
    let tenant_id = tx.proposal().tenant_id;
    drop(tx);
    let mut user = UserTx::begin(&state.db, user_id).await?;
    let member = user.belongs_to(tenant_id).await?.is_some();
    drop(user);
    Ok((begin(state, token).await?, member))
}

/// Por que a resposta não entrou. O link pode ter sido trocado ou cancelado nesse meio-tempo.
async fn why_closed(state: &AppState, token: &Token) -> Result<AppError, AppError> {
    let tx = begin(state, token).await?;
    Ok(match tx.proposal().state {
        ProposalState::Approved | ProposalState::Rejected => AppError::AlreadyAnswered,
        ProposalState::Expired => AppError::ProposalExpired,
        _ => AppError::Internal("proposta em aberto recusou a resposta"),
    })
}

/// O que foi enviado, se ainda pode ser visto.
fn document(proposal: &LinkedProposal) -> Result<Option<ProposalDocument>, AppError> {
    let stored = proposal.document.as_deref();
    Ok(stored
        .map(StoredDocument::parse)
        .transpose()?
        .map(|document| document.shown))
}

fn shown(proposal: &LinkedProposal, viewing_as_member: bool) -> Result<PublicProposal, AppError> {
    let (state, decision) = match proposal.state {
        ProposalState::Sent | ProposalState::Viewed => (PublicState::Sent, None),
        ProposalState::Approved => (PublicState::Approved, Some(Decision::Approved)),
        ProposalState::Rejected => (PublicState::Rejected, Some(Decision::Rejected)),
        ProposalState::Expired => (PublicState::Expired, None),
        ProposalState::Draft | ProposalState::Canceled => {
            return Err(AppError::Internal("proposta sem link foi aberta"));
        }
    };
    let answer = decision
        .zip(proposal.closed_at)
        .map(|(decision, at)| PublicAnswer {
            decision,
            by_client: proposal.decision_name.is_some(),
            name: proposal
                .decision_name
                .as_ref()
                .unwrap_or(&proposal.company)
                .clone(),
            at,
        });
    Ok(PublicProposal {
        state,
        company: proposal.company.clone(),
        number: proposal.number,
        valid_until: proposal.valid_until,
        document: document(proposal)?,
        answer,
        viewing_as_member,
        logo: proposal.has_logo,
    })
}

/// Avisa quem enviou, sem segurar a resposta ao cliente. Se falhar, a resposta já vale.
fn notify(state: &AppState, proposal: &LinkedProposal, decision: Decision) {
    let Some(sender) = proposal.sent_by else {
        return;
    };
    let (tenant_id, id, number) = (proposal.tenant_id, proposal.id, proposal.number);
    let app = state.clone();
    state.background.spawn(async move {
        match recipient(&app, sender, tenant_id).await {
            Ok(Some((slug, email))) => {
                let origin = &app.settings.app_origin;
                let mail = templates::proposal_answered(origin, &slug, id, number, decision);
                deliver(&app.mailer, &mail.to(email)).await;
            }
            // Quem enviou não está mais na empresa.
            Ok(None) => {}
            Err(error) => tracing::error!(%error, "aviso de resposta não enviado"),
        }
    });
}

/// Endereço da empresa e e-mail de quem enviou, se ainda participa dela.
async fn recipient(
    state: &AppState,
    user_id: Uuid,
    tenant_id: Uuid,
) -> Result<Option<(String, String)>, AppError> {
    let mut tx = UserTx::begin(&state.db, user_id).await?;
    let slug = tx.belongs_to(tenant_id).await?;
    drop(tx);
    let Some(slug) = slug else {
        return Ok(None);
    };
    let email = sqlx::query_scalar!(
        r#"SELECT email::text AS "email!" FROM users WHERE id = $1"#,
        user_id
    )
    .fetch_optional(&state.db)
    .await?;
    Ok(email.map(|email| (slug, email)))
}
