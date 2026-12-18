use sea_orm_migration::{prelude::*, schema::*};

use crate::m20261122_114741_create_user::User;
use crate::m20261122_191515_create_bsp::Bsp;
use crate::m20261123_094738_create_brp::Brp;
use crate::m20261123_152956_create_asset::Asset;
use crate::m20261204_152931_add_creation_information::TenantTableIden;
use crate::m20261212_083547_add_soft_delete::SoftDeleteColumns::ClosedBy;
pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20261212_083547_add_soft_delete"
    }
}
impl Migration {
    fn tenant_tables_iden() -> [TenantTableIden; 3] {
        [
            TenantTableIden {
                table_name: Asset::Table.to_string(),
                org_id_col: Asset::OrgId.to_string(),
            },
            TenantTableIden {
                table_name: Brp::Table.to_string(),
                org_id_col: Brp::OrgId.to_string(),
            },
            TenantTableIden {
                table_name: Bsp::Table.to_string(),
                org_id_col: Bsp::OrgId.to_string(),
            },
        ]
    }
}
/// Creates statement for created_at , created_by columns
pub(super) fn add_soft_delete_statement(
    table_name: String,
    org_id_col_name: String,
) -> TableAlterStatement {
    Table::alter()
        .table(table_name.clone())
        .add_column(timestamp_with_time_zone_null(SoftDeleteColumns::ClosedAt))
        .add_column(big_integer_null(SoftDeleteColumns::ClosedBy))
        .add_foreign_key(
            TableForeignKey::new()
                .from_tbl(table_name)
                .from_col(SoftDeleteColumns::ClosedBy)
                .from_col(org_id_col_name)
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
        for tenant_table_iden in Self::tenant_tables_iden() {
            let TenantTableIden { table_name, org_id_col } = tenant_table_iden;
            manager
                .execute(add_soft_delete_statement(table_name.clone(), org_id_col))
                .await?;
            // Make sure closed_at and closed_by are both null or not at the same time
            let checks = format!(
                r#"ALTER TABLE {table_name}
                    ADD CONSTRAINT close_coherence_check
                    CHECK ((closed_by IS NULL) =(closed_at IS NULL))"#
            );
            manager.get_connection().execute_unprepared(&checks).await?;
        }
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        for tenant_table_iden in Self::tenant_tables_iden() {
            manager
                .execute(
                    Table::alter()
                        .table(tenant_table_iden.table_name)
                        .drop_column(SoftDeleteColumns::ClosedAt)
                        .drop_column(ClosedBy)
                        .to_owned(),
                )
                .await?;
        }
        Ok(())
    }
}

#[derive(Iden)]
pub enum SoftDeleteColumns {
    ClosedBy,
    ClosedAt,
}
