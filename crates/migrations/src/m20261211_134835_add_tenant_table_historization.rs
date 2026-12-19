use crate::{
    m20261122_114741_create_user::User,
    m20261123_162219_create_asset_bsp_association::AssetBspAssociation,
    m20261204_152931_add_creation_information::{CreationInfoCols, TenantTableIden},
    m20261210_184458_separate_brp_from_asset::AssetBrpAssociation,
};
use sea_orm_migration::{prelude::*, schema::*};
pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20261211_134835_add_tenant_table_historization"
    }
}
impl Migration {
    fn tenant_tables_iden() -> [TenantTableIden; 2] {
        [
            TenantTableIden {
                table_name: AssetBspAssociation::Table.to_string(),
                org_id_col: AssetBspAssociation::OrgId.to_string(),
            },
            TenantTableIden {
                table_name: AssetBrpAssociation::Table.to_string(),
                org_id_col: AssetBrpAssociation::OrgId.to_string(),
            },
        ]
    }
}

/// Creates validity columns with flexible schema with a nullable
/// valid_from so rows in table are not rejected before filling
/// and making it non nullable.
fn initial_schema_validity_columns_statement(
    table_name: String,
    table_org_id_col_name: String,
) -> TableAlterStatement {
    Table::alter()
        .table(table_name.clone())
        .add_column(timestamp_with_time_zone_null(ValidityColumns::ValidFrom))
        .add_column(timestamp_with_time_zone_null(ValidityColumns::ValidTo))
        .add_column(timestamp_with_time_zone_null(ValidityColumns::ClosedAt))
        .add_column(big_integer_null(ValidityColumns::ClosedBy))
        .add_foreign_key(
            TableForeignKey::new()
                .from_tbl(table_name)
                .from_col(ValidityColumns::ClosedBy)
                .from_col(table_org_id_col_name)
                .to_tbl(User::Table)
                .to_col(User::Id)
                .to_col(User::OrgId)
                .on_delete(ForeignKeyAction::Restrict)
                .on_update(ForeignKeyAction::Restrict),
        )
        .to_owned()
}
/// Fills valid_from column with created_at as initialization.
fn fill_valid_from_with_created_at(table_name: String) -> UpdateStatement {
    Query::update()
        .table(table_name.clone())
        .value(ValidityColumns::ValidFrom, Expr::col(CreationInfoCols::CreatedAt))
        .to_owned()
}

fn non_nullable_valid_from(table_name: String) -> TableAlterStatement {
    Table::alter()
        .table(table_name)
        .modify_column(ColumnDef::new(ValidityColumns::ValidFrom).not_null())
        .to_owned()
}
#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // Replace primary key with one on surrogate key
        manager
            .alter_table(
                Table::alter()
                    .table(AssetBspAssociation::Table)
                    .drop_constraint("asset_bsp_association_pkey")
                    .to_owned(),
            )
            .await?;
        manager
            .alter_table(
                Table::alter()
                    .table(AssetBspAssociation::Table)
                    .add_column(big_pk_auto(AddedColumnsBspAssociation::Id))
                    .to_owned(),
            )
            .await?;

        for tenant_table_iden in Self::tenant_tables_iden() {
            let TenantTableIden { table_name, org_id_col } = tenant_table_iden;
            manager
                .execute(initial_schema_validity_columns_statement(
                    table_name.clone(),
                    org_id_col,
                ))
                .await?;
            manager.execute(fill_valid_from_with_created_at(table_name.clone())).await?;
            manager.execute(non_nullable_valid_from(table_name.clone())).await?;

            // Make sure closed_at and closed_by are both null or not at the same time.
            // Make sure valid_to and valid_from are coherent.
            manager
                .get_connection()
                .execute_unprepared("CREATE EXTENSION IF NOT EXISTS btree_gist")
                .await?;
            let checks_sql = format!(
                r#"ALTER TABLE "{table_name}"
                     ADD CONSTRAINT "{table_name}_close_coherence_check"
                       CHECK ((closed_by IS NULL) = (closed_at IS NULL)),
                     ADD CONSTRAINT "{table_name}_validity_coherence_check"
                       CHECK (valid_to > valid_from)"#
            );
            manager.get_connection().execute_unprepared(&checks_sql).await?;
        }
        // One BRP per asset at a time; one BSP per asset and service at a time.
        // Note: For Bsp association this was mistakenly exclude same asset on different
        // BSPs at a time which is not correct.
        for (table_name, keys) in [
            (AssetBrpAssociation::Table.to_string(), "asset_id WITH ="),
            (
                AssetBspAssociation::Table.to_string(),
                "asset_id WITH =, service_type WITH =",
            ),
        ] {
            manager
                .get_connection()
                .execute_unprepared(&format!(
                    r#"ALTER TABLE "{table_name}"
                    ADD CONSTRAINT "{table_name}_no_overlapping_validity"
                    EXCLUDE USING gist ({keys}, tstzrange(valid_from, valid_to) WITH &&)"#
                ))
                .await?;
        }
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // Drop added surrogate key to asse_bsp_association
        manager
            .alter_table(
                Table::alter()
                    .table(AssetBspAssociation::Table)
                    .drop_column(AddedColumnsBspAssociation::Id)
                    .to_owned(),
            )
            .await?;
        // Add back dropped primary key on asset_bsp_association
        manager
            .get_connection()
            .execute_unprepared(
                r#"ALTER TABLE "asset_bsp_association"
                     ADD CONSTRAINT "asset_bsp_association_pkey"
                     PRIMARY KEY ("asset_id", "country_code")"#,
            )
            .await?;
        // Drop validity columns
        for table_iden in Self::tenant_tables_iden() {
            manager
                .execute(
                    Table::alter()
                        .table(table_iden.table_name)
                        .drop_column(ValidityColumns::ClosedAt)
                        .drop_column(ValidityColumns::ClosedBy)
                        .drop_column(ValidityColumns::ValidFrom)
                        .drop_column(ValidityColumns::ValidTo)
                        .to_owned(),
                )
                .await?;
        }
        Ok(())
    }
}
#[derive(Iden)]
pub enum AddedColumnsBspAssociation {
    Id,
}
#[derive(Iden)]
pub enum ValidityColumns {
    ValidFrom,
    ValidTo,
    ClosedAt,
    ClosedBy,
}
