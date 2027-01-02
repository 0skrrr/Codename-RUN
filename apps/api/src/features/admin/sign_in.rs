use super::{
    AdminState,
    error::{AdminError, AdminErrorCode, Input},
    log::{self, Action, Entry},
    one_time_codes, passwords,
    session::{self, Role, SignedInAdmin},
};
use axum::{extract::State, response::Response};
use serde::Deserialize;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

const MAX_RECENT_ATTEMPTS: i64 = 10;
const ATTEMPT_MINUTES: i32 = 15;

const FIND_ADMIN: &str = "
    SELECT id, name, role, password_hash, code_secret
    FROM admins WHERE name = $1 AND password_hash IS NOT NULL
";
const COUNT_ATTEMPTS: &str = "
    SELECT count(*) FROM admin_sign_in_attempts
    WHERE admin_id = $1 AND attempted_at > now() - make_interval(mins => $2)
";
const REMEMBER_ATTEMPT: &str = "INSERT INTO admin_sign_in_attempts (admin_id) VALUES ($1)";
const FORGET_ATTEMPTS: &str = "DELETE FROM admin_sign_in_attempts WHERE admin_id = $1";
const USE_CODE_STEP: &str = "
    UPDATE admins SET last_code_step = $2
    WHERE id = $1 AND (last_code_step IS NULL OR last_code_step < $2)
";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Credentials {
    name: String,
    password: String,
    code: String,
}

#[derive(FromRow)]
struct AdminWithPassword {
    id: Uuid,
    name: String,
    role: Role,
    password_hash: String,
    code_secret: Vec<u8>,
}

pub async fn sign_in(
    State(state): State<AdminState>,
    Input(credentials): Input<Credentials>,
) -> Result<Response, AdminError> {
    let pool = state.database.pool().await?;
    let admin: Option<AdminWithPassword> = sqlx::query_as(FIND_ADMIN)
        .bind(normal_name(&credentials.name))
        .fetch_optional(pool)
        .await?;
    let Some(admin) = admin else {
        passwords::is_correct(None, credentials.password).await?;
        return Err(AdminErrorCode::SignInRefused.into());
    };
    count_attempt(pool, admin.id).await?;
    let hash = Some(admin.password_hash);
    let is_password_correct = passwords::is_correct(hash, credentials.password).await?;
    let step = one_time_codes::matching_step(&admin.name, admin.code_secret, &credentials.code)?;
    let Some(step) = step.filter(|_| is_password_correct) else {
        return Err(AdminErrorCode::SignInRefused.into());
    };
    let mut transaction = pool.begin().await?;
    let used = sqlx::query(USE_CODE_STEP)
        .bind(admin.id)
        .bind(step)
        .execute(&mut *transaction)
        .await?;
    if used.rows_affected() == 0 {
        return Err(AdminErrorCode::SignInRefused.into());
    }
    sqlx::query(FORGET_ATTEMPTS)
        .bind(admin.id)
        .execute(&mut *transaction)
        .await?;
    let entry = Entry {
        admin_name: &admin.name,
        action: Action::SignedIn,
        target: "",
        note: "",
    };
    log::write(&mut transaction, entry).await?;
    let admin = SignedInAdmin {
        id: admin.id,
        name: admin.name,
        role: admin.role,
    };
    let response = session::start(&mut transaction, &state, admin).await?;
    transaction.commit().await?;
    Ok(response)
}

pub fn normal_name(name: &str) -> String {
    name.trim().to_lowercase()
}

async fn count_attempt(pool: &PgPool, admin_id: Uuid) -> Result<(), AdminError> {
    let recent: i64 = sqlx::query_scalar(COUNT_ATTEMPTS)
        .bind(admin_id)
        .bind(ATTEMPT_MINUTES)
        .fetch_one(pool)
        .await?;
    if recent >= MAX_RECENT_ATTEMPTS {
        return Err(AdminErrorCode::TooManyAttempts.into());
    }
    sqlx::query(REMEMBER_ATTEMPT)
        .bind(admin_id)
        .execute(pool)
        .await?;
    Ok(())
}
