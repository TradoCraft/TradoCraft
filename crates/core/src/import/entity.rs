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

use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::auth::{CurrentUser, Permission};
use crate::csv_io::ImportReport;
use crate::error::AppResult;
use crate::import::engine::{self, RunOptions};
use crate::import::external_refs::RESERVED_FIELDS;
use crate::import::importable::{ColumnFamily, ImportDescription, Importable, CUSTOM_FIELD_FIELD};
use crate::import::{ExportTable, Row, Table};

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

/// The `(id, import key)` pairs of records; None when the entity cannot tell.
type RecordKeys = Option<Vec<(Uuid, String)>>;

type KeysOfFn = for<'a> fn(
    &'a mut PgConnection,
    &'a CurrentUser,
    &'a [Uuid],
) -> BoxFuture<'a, AppResult<RecordKeys>>;

fn keys_of_erased<'a, E: Importable>(
    conn: &'a mut PgConnection,
    user: &'a CurrentUser,
    ids: &'a [Uuid],
) -> BoxFuture<'a, AppResult<RecordKeys>> {
    Box::pin(async move {
        let mut keys = E::keys_of(conn, user, ids).await?;
        if let Some(keys) = &mut keys {
            keys.retain(|(_, key)| E::is_lookup_key(key));
        }
        Ok(keys)
    })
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
    keys_of: KeysOfFn,
    row_key: fn(&Row) -> Option<String>,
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
            keys_of: keys_of_erased::<E>,
            row_key: engine::row_key::<E>,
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

    /// The fields a file or a mapping may name: [`ImportEntity::header`], for an entity with
    /// external references the reserved fields `external_id` and `external_source` (ADR 0103),
    /// and for an entity with custom fields `cf_<key>` (ADR 0118; see
    /// [`crate::import::is_known_field`]).
    pub fn fields(&self) -> Vec<String> {
        let mut fields = self.header();
        if self.description.external_refs {
            fields.extend(RESERVED_FIELDS.iter().map(|f| f.to_string()));
        }
        if self.description.custom_fields.is_some() {
            fields.push(CUSTOM_FIELD_FIELD.to_string());
        }
        fields
    }

    /// Whether the entity has custom fields (ADR 0118).
    pub fn has_custom_fields(&self) -> bool {
        self.description.custom_fields.is_some()
    }

    /// Whether the entity keeps external references (ADR 0103).
    pub fn external_refs(&self) -> bool {
        self.description.external_refs
    }

    /// Whether a row with an external id may leave out its key when the run matches on
    /// `external_id` (ADR 0121).
    pub fn key_optional_with_external_id(&self) -> bool {
        self.description.key_optional_with_external_id
    }

    /// The keys of the stored records among `ids` ([`Importable::keys_of`]); None when the entity
    /// cannot tell.
    pub async fn keys_of(
        &self,
        conn: &mut PgConnection,
        user: &CurrentUser,
        ids: &[Uuid],
    ) -> AppResult<Option<Vec<(Uuid, String)>>> {
        (self.keys_of)(conn, user, ids).await
    }

    /// The key of a row as the engine compares it, optional key columns included; None when a key
    /// column is missing.
    pub fn row_key(&self, row: &Row) -> Option<String> {
        (self.row_key)(row)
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

    /// [`Dummy`] with custom fields.
    struct Custom;

    impl Importable for Custom {
        type Stored = ();
        type Change = ();
        type Context = ();
        const KEY: &'static str = "customs";
        const AUDIT_ENTITY: &'static str = "custom";
        const READ: Permission = Permission::CustomersRead;
        const WRITE: Permission = Permission::CustomersWrite;
        const FILE_STEM: &'static str = "customs";
        const COLUMNS: &'static [Column] = &[Column::new("code", ColumnKind::Code, true)];
        const CUSTOM_FIELDS: Option<&'static str> = Some("customer");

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
    fn an_entity_with_custom_fields_knows_the_cf_family_and_others_do_not() {
        use crate::import::is_known_field;
        let with = ImportEntity::of::<Custom>();
        assert!(with.has_custom_fields());
        assert_eq!(with.describe().custom_fields.as_deref(), Some("customer"));
        assert_eq!(with.header(), ["code"]);
        let fields = with.fields();
        let known: Vec<&str> = fields.iter().map(String::as_str).collect();
        assert!(is_known_field(&known, "cf_service_region"));
        assert!(is_known_field(&known, "cf_x1"));
        assert!(is_known_field(&known, "code"));
        // The key must have the shape of a custom field key.
        for bad in ["cf_", "cf_Region", "cf_1", "cf__x", "cf_a-b", "cf", "xcf_a"] {
            assert!(!is_known_field(&known, bad), "{bad}");
        }
        let without = ImportEntity::of::<Dummy>();
        let fields = without.fields();
        let known: Vec<&str> = fields.iter().map(String::as_str).collect();
        assert!(!is_known_field(&known, "cf_service_region"));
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
                "key_optional_with_external_id": false,
                "families": [],
                "custom_fields": null,
            })
        );
        assert_eq!(entity.fields(), entity.header());
        assert!(!entity.has_custom_fields());
        assert!(!entity.external_refs());
        assert_eq!(format!("{entity:?}"), "ImportEntity { key: \"dummies\" }");
    }
}
