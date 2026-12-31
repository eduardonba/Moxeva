//! Fluxos de conta. Duas regras valem para todos:
//!
//! - o hash da senha é calculado **fora** da transação, para não segurar uma conexão do banco;
//! - quem chama nunca descobre se um e-mail tem conta: a busca e o envio acontecem depois da
//!   resposta.

use uuid::Uuid;

use super::{
    dto::{CompletePasswordResetRequest, CompleteSignupRequest, LoginRequest, SignupLink},
    password::{PasswordIssue, Verdict, check_policy},
    repo::{self, Account, reset_link, signup_link},
    session,
};
use crate::{
    app::AppState,
    modules::users::Me,
    shared::{
        audit::{self, AccountAction, AuditEvent},
        background::deliver,
        error::{AppError, FieldError},
        mail::templates,
        rate_limit::{
            Hit, LOGIN_EMAIL, LOGIN_EMAIL_IP, LOGIN_IP, MAIL_IP, PUBLIC_IP, RESET_EMAIL,
            RESET_EMAIL_IP, SIGNUP_EMAIL, TOKEN_IP,
        },
        request::RequestContext,
        secret::Secret,
        token::Token,
    },
};

/// Pede o link de cadastro. Quem já tem conta recebe um aviso em vez do link.
pub fn request_signup(
    state: &AppState,
    context: &RequestContext,
    email: String,
) -> Result<(), AppError> {
    state.limiter.hit(&MAIL_IP, &context.rate_key(), "")?;
    // Em silêncio: um 429 contaria a qualquer um que alguém já pediu cadastro com esse e-mail.
    if state.limiter.hit(&SIGNUP_EMAIL, &email, "").is_err() {
        return Ok(());
    }
    let task = state.clone();
    state.background.spawn(async move {
        if let Err(error) = send_signup_mail(&task, &email).await {
            tracing::error!(%error, "falha ao preparar o e-mail de cadastro");
        }
    });
    Ok(())
}

async fn send_signup_mail(state: &AppState, email: &str) -> Result<(), AppError> {
    let origin = &state.settings.app_origin;
    let content = if repo::find_account(&state.db, email).await?.is_some() {
        templates::already_registered(origin)
    } else {
        let token = Token::generate()?;
        let mut tx = state.db.begin().await?;
        signup_link::replace(&mut tx, email, &token.hash()).await?;
        tx.commit().await?;
        templates::signup(origin, &token)
    };
    deliver(&state.mailer, &content.to(email)).await;
    Ok(())
}

pub async fn inspect_signup(
    state: &AppState,
    context: &RequestContext,
    token: &Secret,
) -> Result<SignupLink, AppError> {
    let hash = link_hash(state, context, token)?;
    let email = signup_link::peek(&state.db, &hash)
        .await?
        .ok_or(AppError::InvalidLink)?;
    Ok(SignupLink { email })
}

/// Cria a conta e já entra nela.
pub async fn complete_signup(
    state: &AppState,
    context: &RequestContext,
    input: CompleteSignupRequest,
) -> Result<(Me, Token), AppError> {
    let hash = link_hash(state, context, &input.token)?;
    // Confere tudo o que a pessoa pode corrigir antes de gastar o link.
    let email = signup_link::peek(&state.db, &hash)
        .await?
        .ok_or(AppError::InvalidLink)?;
    require_policy("password", &input.password, &email)?;
    let password_hash = state.passwords.hash(input.password).await?;

    let mut tx = state.db.begin().await?;
    signup_link::consume(&mut *tx, &hash)
        .await?
        .ok_or(AppError::InvalidLink)?;
    let id = repo::insert_account(&mut *tx, &input.name, &email, &password_hash)
        .await?
        .ok_or(AppError::InvalidLink)?;
    let session = session::create(&mut tx, id, context).await?;
    audit::record(
        &mut tx,
        &state.settings,
        context,
        AuditEvent {
            action: AccountAction::Signup.into(),
            actor: Some(id),
            entity: Some(("user", id)),
            changes: None,
        },
    )
    .await?;
    tx.commit().await?;

    let me = Me {
        id,
        name: input.name,
        email,
    };
    Ok((me, session))
}

pub async fn login(
    state: &AppState,
    context: &RequestContext,
    input: LoginRequest,
) -> Result<(Me, Token), AppError> {
    let (account, verdict) =
        verify_password(state, context, &input.email, input.password.clone()).await?;
    let (Some(account), Verdict::Match { needs_rehash }) = (&account, verdict) else {
        record_failed_login(state, context, account.map(|found| found.id)).await?;
        return Err(AppError::InvalidCredentials);
    };
    let upgraded = if needs_rehash {
        Some(state.passwords.hash(input.password).await?)
    } else {
        None
    };

    let mut tx = state.db.begin().await?;
    if !repo::confirm_password(
        &mut tx,
        account.id,
        &account.password_hash,
        upgraded.as_deref(),
    )
    .await?
    {
        return Err(AppError::InvalidCredentials);
    }
    let session = session::create(&mut tx, account.id, context).await?;
    audit::record(
        &mut tx,
        &state.settings,
        context,
        AuditEvent {
            action: AccountAction::Login.into(),
            actor: Some(account.id),
            entity: Some(("user", account.id)),
            changes: None,
        },
    )
    .await?;
    tx.commit().await?;

    let me = Me {
        id: account.id,
        name: account.name.clone(),
        email: account.email.clone(),
    };
    Ok((me, session))
}

/// O e-mail digitado não é gravado: às vezes a pessoa digita a senha no campo errado.
async fn record_failed_login(
    state: &AppState,
    context: &RequestContext,
    account: Option<Uuid>,
) -> Result<(), AppError> {
    let mut conn = state.db.acquire().await?;
    audit::record(
        &mut conn,
        &state.settings,
        context,
        AuditEvent {
            action: AccountAction::LoginFailed.into(),
            actor: None,
            entity: account.map(|id| ("user", id)),
            changes: None,
        },
    )
    .await
}

/// Encerra a sessão, se houver uma. Sair duas vezes não é erro.
///
/// Só quem não tinha sessão gasta o limite do endereço: a pessoa veria a tela de quem saiu com a
/// sessão ainda aberta no servidor.
pub async fn logout(
    state: &AppState,
    context: &RequestContext,
    token: Option<Token>,
) -> Result<(), AppError> {
    if let Some(token) = token
        && end_session(state, context, &token).await?
    {
        return Ok(());
    }
    state.limiter.hit(&PUBLIC_IP, &context.rate_key(), "")?;
    Ok(())
}

/// `false` quando o token não abre nenhuma sessão.
async fn end_session(
    state: &AppState,
    context: &RequestContext,
    token: &Token,
) -> Result<bool, AppError> {
    let mut tx = state.db.begin().await?;
    let Some((session_id, user_id)) = session::revoke_token(&mut tx, token).await? else {
        return Ok(false);
    };
    audit::record(
        &mut tx,
        &state.settings,
        context,
        AuditEvent {
            action: AccountAction::Logout.into(),
            actor: Some(user_id),
            entity: Some(("session", session_id)),
            changes: None,
        },
    )
    .await?;
    tx.commit().await?;
    Ok(true)
}

pub fn request_password_reset(
    state: &AppState,
    context: &RequestContext,
    email: String,
) -> Result<(), AppError> {
    let ip = context.rate_key();
    // Este 429 só fala dos pedidos do próprio endereço, então pode ser explícito.
    state
        .limiter
        .hit_all(&[(&MAIL_IP, &ip, ""), (&RESET_EMAIL_IP, &email, &ip)])?;
    // O da conta é silencioso: contaria que outra pessoa andou pedindo links para ela.
    if state.limiter.hit(&RESET_EMAIL, &email, "").is_err() {
        return Ok(());
    }
    let task = state.clone();
    state.background.spawn(async move {
        if let Err(error) = send_password_reset_mail(&task, &email).await {
            tracing::error!(%error, "falha ao preparar o e-mail de recuperação");
        }
    });
    Ok(())
}

async fn send_password_reset_mail(state: &AppState, email: &str) -> Result<(), AppError> {
    let Some(account) = repo::find_account(&state.db, email).await? else {
        return Ok(());
    };
    let token = Token::generate()?;
    let mut tx = state.db.begin().await?;
    reset_link::replace(&mut tx, account.id, &token.hash()).await?;
    tx.commit().await?;
    let content = templates::password_reset(&state.settings.app_origin, &token);
    deliver(&state.mailer, &content.to(account.email)).await;
    Ok(())
}

pub async fn inspect_password_reset(
    state: &AppState,
    context: &RequestContext,
    token: &Secret,
) -> Result<(), AppError> {
    let hash = link_hash(state, context, token)?;
    reset_link::peek(&state.db, &hash)
        .await?
        .map(drop)
        .ok_or(AppError::InvalidLink)
}

/// Troca a senha e encerra todas as sessões: quem recuperou a conta pode estar tirando dela
/// alguém que não devia estar lá.
pub async fn complete_password_reset(
    state: &AppState,
    context: &RequestContext,
    input: CompletePasswordResetRequest,
) -> Result<(), AppError> {
    let hash = link_hash(state, context, &input.token)?;
    let account = reset_link::peek(&state.db, &hash)
        .await?
        .ok_or(AppError::InvalidLink)?;
    require_policy("password", &input.password, &account.email)?;
    let password_hash = state.passwords.hash(input.password).await?;

    let mut tx = state.db.begin().await?;
    if !reset_link::consume(&mut *tx, &hash).await?
        || !repo::change_password(&mut *tx, account.id, &account.password_hash, &password_hash)
            .await?
    {
        return Err(AppError::InvalidLink);
    }
    reset_link::invalidate_all(&mut *tx, account.id).await?;
    session::revoke_all(&mut tx, account.id).await?;
    audit::record(
        &mut tx,
        &state.settings,
        context,
        AuditEvent {
            action: AccountAction::PasswordReset.into(),
            actor: Some(account.id),
            entity: Some(("user", account.id)),
            changes: None,
        },
    )
    .await?;
    tx.commit().await?;

    for limit in [&LOGIN_EMAIL_IP, &LOGIN_EMAIL] {
        state.limiter.clear_subject(limit, &account.email);
    }
    notify_password_changed(state, account.email);
    Ok(())
}

/// Troca a senha de quem está na conta. Os outros dispositivos saem e este recebe uma sessão nova.
pub async fn change_password(
    state: &AppState,
    context: &RequestContext,
    user: &Me,
    current_password: Secret,
    new_password: Secret,
) -> Result<Token, AppError> {
    require_policy("new_password", &new_password, &user.email)?;
    let wrong_password = || {
        AppError::Validation(vec![FieldError::new(
            "current_password",
            "wrong_password",
            "Senha atual incorreta.",
        )])
    };
    let (Some(account), Verdict::Match { .. }) =
        verify_password(state, context, &user.email, current_password).await?
    else {
        return Err(wrong_password());
    };
    let id = account.id;
    let new_hash = state.passwords.hash(new_password).await?;

    let mut tx = state.db.begin().await?;
    if !repo::change_password(&mut *tx, id, &account.password_hash, &new_hash).await? {
        return Err(wrong_password());
    }
    reset_link::invalidate_all(&mut *tx, id).await?;
    session::revoke_all(&mut tx, id).await?;
    let session = session::create(&mut tx, id, context).await?;
    audit::record(
        &mut tx,
        &state.settings,
        context,
        AuditEvent {
            action: AccountAction::PasswordChanged.into(),
            actor: Some(id),
            entity: Some(("user", id)),
            changes: None,
        },
    )
    .await?;
    tx.commit().await?;

    notify_password_changed(state, user.email.clone());
    Ok(session)
}

fn notify_password_changed(state: &AppState, email: String) {
    let mailer = state.mailer.clone();
    let mail = templates::password_changed(&state.settings.app_origin).to(email);
    state
        .background
        .spawn(async move { deliver(&mailer, &mail).await });
}

/// Busca a conta e confere a senha, dentro dos limites de tentativas. A tentativa é contada
/// **antes** da conferência, senão várias ao mesmo tempo passariam do limite, e devolvida se não
/// foi um erro de senha.
pub(crate) async fn verify_password(
    state: &AppState,
    context: &RequestContext,
    email: &str,
    password: Secret,
) -> Result<(Option<Account>, Verdict), AppError> {
    let ip = context.rate_key();
    let hits: [Hit<'_>; 3] = [
        (&LOGIN_EMAIL_IP, email, &ip),
        (&LOGIN_IP, &ip, ""),
        (&LOGIN_EMAIL, email, ""),
    ];
    state.limiter.hit_all(&hits)?;
    let outcome = async {
        let account = repo::find_account(&state.db, email).await?;
        let stored = account.as_ref().map(|found| found.password_hash.clone());
        let verdict = state.passwords.verify(password, stored).await?;
        Ok((account, verdict))
    }
    .await;
    if !matches!(outcome, Ok((_, Verdict::Mismatch))) {
        state.limiter.refund(&hits);
    }
    outcome
}

fn link_hash(
    state: &AppState,
    context: &RequestContext,
    token: &Secret,
) -> Result<[u8; 32], AppError> {
    link_token(state, context, token).map(|token| token.hash())
}

/// Token de um link recebido por e-mail. Cada tentativa conta no limite do endereço IP, que é o
/// mesmo para todos os tipos de link.
pub fn link_token(
    state: &AppState,
    context: &RequestContext,
    token: &Secret,
) -> Result<Token, AppError> {
    state.limiter.hit(&TOKEN_IP, &context.rate_key(), "")?;
    Token::parse(token.expose()).ok_or(AppError::InvalidLink)
}

pub fn require_policy(field: &'static str, password: &Secret, email: &str) -> Result<(), AppError> {
    check_policy(password.expose(), email).map_err(|issue: PasswordIssue| {
        AppError::Validation(vec![FieldError::new(field, issue.code(), issue.message())])
    })
}
