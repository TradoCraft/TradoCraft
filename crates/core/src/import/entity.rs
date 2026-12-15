//! A type-erased handle on an [`Importable`]: a registry and a background worker call entities
//! without knowing their types.
//!
//! ```ignore
//! let entity = tradocraft_crm::customers_import();
//! entity.require_write(&user)?;
//! let report = entity.run(&pool, &user, &table, &RunOptions::new(format)).await?;
//! let export = entity.export(&pool, &user).await?; // header and rows
//! ```

use std::future::Future;
use std::pin::Pin;

use sqlx::PgPool;

use crate::auth::{CurrentUser, Permission};
use crate::csv_io::ImportReport;
use crate::error::AppResult;
use crate::import::engine::{self, RunOptions};
use crate::import::external_refs::RESERVED_FIELDS;
use crate::import::importable::{ColumnFamily, ImportDescription, Importable};
use crate::import::{ExportTable, Table};

/// A boxed, sendable future.
pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

type RunFn = for<'a> fn(
    &'a PgPool,
    &'a CurrentUser,
    &'a Table,
    &'a RunOptions<'a>,
) -> BoxFuture<'a, AppResult<ImportReport>>;

type ExportFn = for<'a> fn(&'a PgPool, &'a CurrentUser) -> BoxFuture<'a, AppResult<ExportTable>>;

fn run_erased<'a, E: Importable>(
    pool: &'a PgPool,
    user: &'a CurrentUser,
    table: &'a Table,
    options: &'a RunOptions<'a>,
) -> BoxFuture<'a, AppResult<ImportReport>> {
    Box::pin(engine::run_import::<E>(pool, user, table, options))
}

type FamiliesFn =
    for<'a> fn(&'a PgPool, &'a CurrentUser) -> BoxFuture<'a, AppResult<Vec<ColumnFamily>>>;

fn families_erased<'a, E: Importable>(
    pool: &'a PgPool,
    user: &'a CurrentUser,
) -> BoxFuture<'a, AppResult<Vec<ColumnFamily>>> {
    Box::pin(E::family_members(pool, user))
}

fn export_erased<'a, E: Importable>(
    pool: &'a PgPool,
    user: &'a CurrentUser,
) -> BoxFuture<'a, AppResult<ExportTable>> {
    Box::pin(engine::export_rows::<E>(pool, user))
}

/// One importable entity, whatever its type: its description, its permissions and function
/// pointers to the engine instantiated for it. Build it with [`ImportEntity::of`].
#[derive(Clone)]
pub struct ImportEntity {
    description: ImportDescription,
    read: Permission,
    write: Permission,
    run: RunFn,
    export: ExportFn,
    families: FamiliesFn,
    normalize_key: fn(String) -> String,
}

impl ImportEntity {
    /// The handle of the entity `E`.
    pub fn of<E: Importable>() -> Self {
        ImportEntity {
            description: E::describe(),
            read: E::READ,
            write: E::WRITE,
            run: run_erased::<E>,
            export: export_erased::<E>,
            families: families_erased::<E>,
            normalize_key: E::normalize_key,
        }
    }

    /// The entity's key, columns and names.
    pub fn describe(&self) -> &ImportDescription {
        &self.description
    }

    /// The description with the keys of its keyed column families for the company of `user`.
    pub async fn describe_for(
        &self,
        pool: &PgPool,
        user: &CurrentUser,
    ) -> AppResult<ImportDescription> {
        let mut description = self.description.clone();
        if description.columns.iter().any(|c| c.per_key) {
            description.families = (self.families)(pool, user).await?;
        }
        Ok(description)
    }

    /// The fields a file is bound against, in export order: the column names, `<prefix>_*` for a
    /// per-language family (see [`crate::import::is_known_field`]).
    pub fn header(&self) -> Vec<String> {
        self.description.columns.iter().map(|c| c.field()).collect()
    }

    /// The fields a file or a mapping may name: [`ImportEntity::header`] and, for an entity with
    /// external references, the reserved fields `external_id` and `external_source` (ADR 0103).
    pub fn fields(&self) -> Vec<String> {
        let mut fields = self.header();
        if self.description.external_refs {
            fields.extend(RESERVED_FIELDS.iter().map(|f| f.to_string()));
        }
        fields
    }

    /// Whether the entity keeps external references (ADR 0103).
    pub fn external_refs(&self) -> bool {
        self.description.external_refs
    }

    /// Canonicalises the key from a file before comparing records.
    pub fn normalize_key(&self, key: String) -> String {
        (self.normalize_key)(key)
    }

    /// Needed to export the entity.
    pub fn read_permission(&self) -> Permission {
        self.read
    }

    /// Needed to import the entity.
    pub fn write_permission(&self) -> Permission {
        self.write
    }

    /// Runs an import of the bound `table` as `user` ([`engine::run_import`]). The caller checks
    /// the permission first (see [`ImportEntity::write_permission`]).
    pub async fn run(
        &self,
        pool: &PgPool,
        user: &CurrentUser,
        table: &Table,
        options: &RunOptions<'_>,
    ) -> AppResult<ImportReport> {
        (self.run)(pool, user, table, options).await
    }

    /// The header and rows of an export as typed cells. Checks the read permission of `user`.
    pub async fn export(&self, pool: &PgPool, user: &CurrentUser) -> AppResult<ExportTable> {
        (self.export)(pool, user).await
    }
}

impl std::fmt::Debug for ImportEntity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ImportEntity")
            .field("key", &self.description.key)
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::AppError;
    use crate::import::{Cells, Column, ColumnKind, Row};
    use sqlx::PgConnection;
    use uuid::Uuid;

    /// An entity that never touches a database: enough to check the description and the handle.
    struct Dummy;

    fn unsupported<T>() -> AppResult<T> {
        Err(AppError::Validation("not used".into()))
    }

    impl Importable for Dummy {
        type Stored = ();
        type Change = ();
        type Context = ();
        const KEY: &'static str = "dummies";
        const AUDIT_ENTITY: &'static str = "dummy";
        const READ: Permission = Permission::CustomersRead;
        const WRITE: Permission = Permission::CustomersWrite;
        const FILE_STEM: &'static str = "dummies";
        const COLUMNS: &'static [Column] = &[
            Column::new("code", ColumnKind::Code, true),
            Column::new("price", ColumnKind::Decimal, false),
            Column::per_language("label", ColumnKind::Text),
        ];

        async fn context(_: &mut PgConnection, _: &CurrentUser, _: &Table) -> AppResult<()> {
            unsupported()
        }
        async fn load(
            _: &mut PgConnection,
            _: &CurrentUser,
            _: &[String],
        ) -> AppResult<Vec<(String, ())>> {
            unsupported()
        }
        fn stored_id(_: &()) -> Uuid {
            Uuid::nil()
        }
        async fn plan_row(
            _: &mut PgConnection,
            _: &CurrentUser,
            _: &mut (),
            _: &str,
            _: Option<&()>,
            _: &Row,
            _: &mut Cells<'_>,
        ) -> AppResult<()> {
            unsupported()
        }
        fn unchanged(_: &(), _: &()) -> bool {
            false
        }
        async fn create(_: &mut PgConnection, _: &CurrentUser, _: Uuid, _: &()) -> AppResult<()> {
            unsupported()
        }
        async fn update(_: &mut PgConnection, _: &CurrentUser, _: Uuid, _: &()) -> AppResult<()> {
            unsupported()
        }
        async fn export(_: &PgPool, _: &CurrentUser) -> AppResult<ExportTable> {
            unsupported()
        }
    }

    #[test]
    fn the_handle_describes_the_entity() {
        let entity = ImportEntity::of::<Dummy>();
        assert_eq!(entity.header(), ["code", "price", "label_*"]);
        assert_eq!(entity.read_permission(), Permission::CustomersRead);
        assert_eq!(entity.write_permission(), Permission::CustomersWrite);
        assert_eq!(
            serde_json::to_value(entity.describe()).unwrap(),
            serde_json::json!({
                "key": "dummies",
                "audit_entity": "dummy",
                "key_column": "code",
                "key_columns": ["code"],
                "file_stem": "dummies",
                "columns": [
                    {"name": "code", "kind": "code", "required": true, "per_language": false, "per_key": false},
                    {"name": "price", "kind": "decimal", "required": false, "per_language": false, "per_key": false},
                    {"name": "label", "kind": "text", "required": false, "per_language": true, "per_key": false},
                ],
                "required_any": [],
                "external_refs": false,
                "families": [],
            })
        );
        assert_eq!(entity.fields(), entity.header());
        assert!(!entity.external_refs());
        assert_eq!(format!("{entity:?}"), "ImportEntity { key: \"dummies\" }");
    }
}
