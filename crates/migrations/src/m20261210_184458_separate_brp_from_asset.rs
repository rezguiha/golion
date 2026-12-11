use sea_orm_migration::{prelude::*, schema::*};

use crate::{
    m20261123_094738_create_brp::Brp, m20261123_152956_create_asset::Asset,
    m20261204_152931_add_creation_information::add_creation_columns_statement,
};

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20261210_184458_separate_brp_from_asset"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // Add unique constraint on brp table to be able to create
        // composite foreign key to it.
        manager
            .create_index(
                Index::create()
                    .table(Brp::Table)
                    .col(Brp::Id)
                    .col(Brp::OrgId)
                    .col(Brp::CountryCode)
                    .unique()
                    .name("brp_org_country_unique")
                    .to_owned(),
            )
            .await?;
        // Create base association table
        manager
            .create_table(
                Table::create()
                    .table(AssetBrpAssociation::Table)
                    .col(big_pk_auto(AssetBrpAssociation::Id))
                    .col(big_integer(AssetBrpAssociation::AssetId))
                    .col(big_integer(AssetBrpAssociation::OrgId))
                    .col(big_integer(AssetBrpAssociation::BrpId))
                    .col(char_len(AssetBrpAssociation::CountryCode, 3))
                    // Link the association to an asset of an organization
                    // in a particular country.
                    .foreign_key(
                        ForeignKey::create()
                            .from(
                                AssetBrpAssociation::Table,
                                (
                                    AssetBrpAssociation::AssetId,
                                    AssetBrpAssociation::OrgId,
                                    AssetBrpAssociation::CountryCode,
                                ),
                            )
                            .to(
                                Asset::Table,
                                (Asset::Id, Asset::OrgId, Asset::CountryCode),
                            ),
                    )
                    // Link the association to a brp of the same org in the same
                    // country.
                    .foreign_key(
                        ForeignKey::create()
                            .from_tbl(AssetBrpAssociation::Table)
                            .from_col(AssetBrpAssociation::BrpId)
                            .from_col(AssetBrpAssociation::OrgId)
                            .from_col(AssetBrpAssociation::CountryCode)
                            .to_tbl(Brp::Table)
                            .to_col(Brp::Id)
                            .to_col(Brp::OrgId)
                            .to_col(Brp::CountryCode)
                            .on_delete(ForeignKeyAction::Restrict),
                    )
                    .to_owned(),
            )
            .await?;

        // Add creation columns
        manager
            .alter_table(add_creation_columns_statement(
                AssetBrpAssociation::Table.to_string(),
                AssetBrpAssociation::OrgId.to_string(),
            ))
            .await?;
        // Seed table with data from asset table to avoid losing data
        // when column brp_id is dropped.
        manager
            .get_connection()
            .execute_unprepared(
                "INSERT INTO asset_brp_association
                    (asset_id, org_id, brp_id, country_code, created_at, created_by)
                SELECT id, org_id, brp_id, country_code, created_at, created_by
                FROM asset",
            )
            .await?;
        // Drop the brp id column safely.
        manager
            .alter_table(
                Table::alter().table(Asset::Table).drop_column(Asset::BrpId).to_owned(),
            )
            .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // Drop the created index on brp table
        manager
            .drop_index(
                Index::drop().table(Brp::Table).name("brp_org_country_unique").to_owned(),
            )
            .await?;
        // Add brp_id column as null column.
        manager
            .alter_table(
                Table::alter()
                    .table(Asset::Table)
                    // Initialize with null column first before repopulating.
                    .add_column(big_integer_null(Asset::BrpId).null())
                    .to_owned(),
            )
            .await?;
        // Repopulate brp_id column in asset from asset_brp_association.
        manager
            .get_connection()
            .execute_unprepared(
                "UPDATE asset AS a
                    SET brp_id = aba.brp_id
                    FROM asset_brp_association AS aba
                    WHERE aba.asset_id = a.id",
            )
            .await?;
        manager
            .alter_table(
                Table::alter()
                    .table(Asset::Table)
                    // Switch it back to non null.
                    .modify_column(ColumnDef::new(Asset::BrpId).big_integer().not_null())
                    // Add back deleted foreign keys related to brp from original table
                    .add_foreign_key(
                        TableForeignKey::new()
                            .from_tbl(Asset::Table)
                            .from_col(Asset::BrpId)
                            .from_col(Asset::OrgId)
                            .to_tbl(Brp::Table)
                            .to_col(Brp::Id)
                            .to_col(Brp::OrgId),
                    )
                    .to_owned(),
            )
            .await?;
        manager
            .drop_table(Table::drop().table(AssetBrpAssociation::Table).to_owned())
            .await?;

        Ok(())
    }
}
#[allow(unused)]
#[derive(Iden)]
pub enum AssetBrpAssociation {
    Table,
    Id,
    AssetId,
    OrgId,
    BrpId,
    CountryCode,
    CreatedAt,
    CreatedBy,
}
