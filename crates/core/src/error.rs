use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Serialize;
use utoipa::ToSchema;

pub type AppResult<T> = Result<T, AppError>;

/// Code of a conflict that passes: sending the same request again can succeed.
pub const RETRY: &str = "retry";

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("not authenticated")]
    Unauthorized,
    #[error("{0}")]
    Forbidden(String),
    #[error("{0} not found")]
    NotFound(&'static str),
    #[error("{0}")]
    Validation(String),
    #[error("{0}")]
    Conflict(String),
    /// A conflict a client has to tell apart from other conflicts: `code` is a stable identifier.
    #[error("{1}")]
    ConflictCode(&'static str, String),
    /// A service this request depends on does not answer; the same request can succeed later.
    #[error("{0}")]
    Unavailable(&'static str),
    #[error(transparent)]
    Internal(#[from] anyhow::Error),
}

/// A failure deep in the work that the people of the company can repair themselves, for
/// example a mistake in their own document template. Carried inside an `anyhow` error; when one
/// reaches the response, the caller gets its sentence with status 422 in place of
/// "internal server error".
#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct Repairable(pub String);

fn repairable(e: &anyhow::Error) -> Option<&Repairable> {
    e.chain().find_map(|cause| cause.downcast_ref())
}

/// Error body returned by every endpoint.
#[derive(Debug, Serialize, ToSchema)]
pub struct ErrorBody {
    /// Machine-readable code: unauthorized, forbidden, not_found, validation, conflict, unavailable, internal.
    pub error: &'static str,
    /// Stable identifier for errors a client must tell apart; absent for the rest.
    /// For example `repair_status_changed`, or `retry` for a passing conflict worth sending again.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<&'static str>,
    pub message: String,
}

impl AppError {
    fn parts(&self) -> (StatusCode, &'static str) {
        match self {
            AppError::Unauthorized => (StatusCode::UNAUTHORIZED, "unauthorized"),
            AppError::Forbidden(_) => (StatusCode::FORBIDDEN, "forbidden"),
            AppError::NotFound(_) => (StatusCode::NOT_FOUND, "not_found"),
            AppError::Validation(_) => (StatusCode::UNPROCESSABLE_ENTITY, "validation"),
            AppError::Conflict(_) | AppError::ConflictCode(..) => {
                (StatusCode::CONFLICT, "conflict")
            }
            AppError::Unavailable(_) => (StatusCode::SERVICE_UNAVAILABLE, "unavailable"),
            AppError::Internal(e) if repairable(e).is_some() => {
                (StatusCode::UNPROCESSABLE_ENTITY, "validation")
            }
            AppError::Internal(_) => (StatusCode::INTERNAL_SERVER_ERROR, "internal"),
        }
    }
}

impl From<sqlx::Error> for AppError {
    fn from(e: sqlx::Error) -> Self {
        if let sqlx::Error::Database(db) = &e {
            // 23505 unique_violation, 23503 foreign_key_violation, 23514 check_violation
            match db.code().as_deref() {
                Some("23505") => {
                    return AppError::Conflict("a record with this key already exists".into())
                }
                Some("23503") => {
                    return AppError::Validation("a referenced record does not exist".into())
                }
                Some("23514") => {
                    if let Some(constraint) = db.constraint() {
                        tracing::warn!(
                            constraint,
                            detail = db.message(),
                            "database check constraint violated"
                        );
                        return AppError::Validation(
                            "a value violates a validation constraint".into(),
                        );
                    }
                    // Deliberate PL/pgSQL trigger `RAISE EXCEPTION ... USING ERRCODE = '23514'`
                    // carries no constraint name and provides user-facing business-rule guidance.
                    return AppError::Validation(db.message().to_string());
                }
                // 40P01 deadlock_detected, 40001 serialization_failure: PostgreSQL rolled the
                // transaction back and nothing was written, so the same request can simply be sent
                // again (imports retry it on their own). The code tells a client this conflict is
                // passing, unlike one that the same request would meet again.
                Some("40P01" | "40001") => {
                    return AppError::ConflictCode(
                        RETRY,
                        "the request ran into a concurrent change; please try again".into(),
                    )
                }
                _ => {}
            }
        }
        AppError::Internal(e.into())
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, code) = self.parts();
        let detail = match &self {
            AppError::ConflictCode(c, _) => Some(*c),
            _ => None,
        };
        let message = match &self {
            AppError::Internal(e) => match repairable(e) {
                Some(r) => {
                    tracing::warn!(error = ?e, "repairable failure");
                    r.0.clone()
                }
                None => {
                    tracing::error!(error = ?e, "internal error");
                    "internal server error".to_string()
                }
            },
            other => other.to_string(),
        };
        (
            status,
            Json(ErrorBody {
                error: code,
                code: detail,
                message,
            }),
        )
            .into_response()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::error::{DatabaseError, ErrorKind};
    use std::borrow::Cow;

    #[derive(Debug)]
    struct Fake(Option<&'static str>, &'static str);

    impl std::fmt::Display for Fake {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str(self.message())
        }
    }
    impl std::error::Error for Fake {}
    impl DatabaseError for Fake {
        fn message(&self) -> &str {
            "new row for relation \"stock.moves\" violates check constraint \"moves_qty_check\""
        }
        fn code(&self) -> Option<Cow<'_, str>> {
            Some(self.1.into())
        }
        fn constraint(&self) -> Option<&str> {
            self.0
        }
        fn as_error(&self) -> &(dyn std::error::Error + Send + Sync + 'static) {
            self
        }
        fn as_error_mut(&mut self) -> &mut (dyn std::error::Error + Send + Sync + 'static) {
            self
        }
        fn into_error(self: Box<Self>) -> Box<dyn std::error::Error + Send + Sync + 'static> {
            self
        }
        fn kind(&self) -> ErrorKind {
            ErrorKind::CheckViolation
        }
    }

    #[test]
    fn check_constraint_errors_do_not_name_the_schema() {
        let e = AppError::from(sqlx::Error::Database(Box::new(Fake(
            Some("moves_qty_check"),
            "23514",
        ))));
        let AppError::Validation(m) = e else {
            panic!("not a validation error")
        };
        assert!(
            !m.contains("stock.moves") && !m.contains("moves_qty_check"),
            "{m}"
        );
    }

    #[test]
    fn a_deadlock_is_a_conflict_to_retry() {
        for code in ["40P01", "40001"] {
            let e = AppError::from(sqlx::Error::Database(Box::new(Fake(None, code))));
            assert!(
                matches!(e, AppError::ConflictCode(RETRY, _)),
                "{code}: {e:?}"
            );
        }
    }
}
