use sea_orm_migration::{
    prelude::*,
    schema::{big_integer, timestamp_with_time_zone_default_now},
};

use crate::{
    m20261122_114741_create_user::User, m20261122_191515_create_bsp::Bsp,
    m20261123_094738_create_brp::Brp, m20261123_152956_create_asset::Asset,
    m20261123_162219_create_asset_bsp_association::AssetBspAssociation,
};

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20261204_152931_add_creation_information"
    }
}

pub(super) struct TenantTableIden {
    pub table_name: String,
    pub org_id_col: String,
}
impl Migration {
    fn tenant_tables_iden() -> [TenantTableIden; 4] {
        [
            TenantTableIden {
                table_name: Bsp::Table.to_string(),
                org_id_col: Bsp::OrgId.to_string(),
            },
            TenantTableIden {
                table_name: Brp::Table.to_string(),
                org_id_col: Brp::OrgId.to_string(),
            },
            TenantTableIden {
                table_name: Asset::Table.to_string(),
                org_id_col: Asset::OrgId.to_string(),
            },
            TenantTableIden {
                table_name: AssetBspAssociation::Table.to_string(),
                org_id_col: AssetBspAssociation::OrgId.to_string(),
            },
        ]
    }
}
/// Creates statement for created_at , created_by columns
pub(super) fn add_creation_columns_statement(
    table_name: String,
    table_org_id_col_name: String,
) -> TableAlterStatement {
    Table::alter()
        .table(table_name.clone())
        .add_column(timestamp_with_time_zone_default_now(CreationInfoCols::CreatedAt))
        .add_column(big_integer(CreationInfoCols::CreatedBy))
        .add_foreign_key(
            TableForeignKey::new()
                .from_tbl(table_name)
                .from_col(CreationInfoCols::CreatedBy)
                .from_col(table_org_id_col_name)
                .to_tbl(User::Table)
                .to_col(User::Id)
                .to_col(User::OrgId)
                .on_delete(ForeignKeyAction::Restrict)
                .on_update(ForeignKeyAction::Restrict),
        )
        .to_owned()
}
#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // Add (user_id,org_id) unique constraint to be able to esatblish foreign
        // key constraint between tenant tables and user table to enforce only organization
        // users being able to create its entities.
        let user_unique_constraint = Index::create()
            .table(User::Table)
            .col(User::Id)
            .col(User::OrgId)
            .unique()
            .to_owned();
        manager.execute(user_unique_constraint).await?;
        // Set constraint on creation user id to point to user table.
        for tenant_table_iden in Self::tenant_tables_iden() {
            let alter_statement = add_creation_columns_statement(
                tenant_table_iden.table_name,
                tenant_table_iden.org_id_col,
            );

            manager.alter_table(alter_statement.to_owned()).await?;
        }
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        for tenant_table_iden in Self::tenant_tables_iden() {
            manager
                .alter_table(
                    Table::alter()
                        .table(tenant_table_iden.table_name)
                        .drop_column(CreationInfoCols::CreatedAt)
                        .drop_column(CreationInfoCols::CreatedBy)
                        .to_owned(),
                )
                .await?;
        }
        Ok(())
    }
}

#[derive(Iden)]
pub(super) enum CreationInfoCols {
    CreatedAt,
    CreatedBy,
}
