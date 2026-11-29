use sea_orm_migration::prelude::*;

use crate::{
    m20261122_130428_create_ancillary_market::AncillaryServiceType,
    m20261122_191515_create_bsp::Bsp, m20261123_152956_create_asset::Asset,
};

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20261123_162219_create_asset_bsp_association"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(AssetBspAssociation::Table)
                    .col(
                        ColumnDef::new(AssetBspAssociation::AssetId)
                            .big_integer()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(AssetBspAssociation::OrgId)
                            .big_integer()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(AssetBspAssociation::BspId)
                            .big_integer()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(AssetBspAssociation::CountryCode)
                            .char_len(3)
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(AssetBspAssociation::ServiceType)
                            .enumeration(
                                AncillaryServiceType::Type,
                                [
                                    AncillaryServiceType::Afrr,
                                    AncillaryServiceType::AfrrFree,
                                    AncillaryServiceType::Fcr,
                                ],
                            )
                            .not_null(),
                    )
                    .primary_key(
                        Index::create()
                            .col(AssetBspAssociation::AssetId)
                            .col(AssetBspAssociation::CountryCode),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .from(
                                AssetBspAssociation::Table,
                                (
                                    AssetBspAssociation::AssetId,
                                    AssetBspAssociation::OrgId,
                                    AssetBspAssociation::CountryCode,
                                ),
                            )
                            .to(
                                Asset::Table,
                                (Asset::Id, Asset::OrgId, Asset::CountryCode),
                            ),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .from_tbl(AssetBspAssociation::Table)
                            .from_col(AssetBspAssociation::BspId)
                            .from_col(AssetBspAssociation::OrgId)
                            .from_col(AssetBspAssociation::CountryCode)
                            .from_col(AssetBspAssociation::ServiceType)
                            .to_tbl(Bsp::Table)
                            .to_col(Bsp::Id)
                            .to_col(Bsp::OrgId)
                            .to_col(Bsp::CountryCode)
                            .to_col(Bsp::ServiceType)
                            .on_delete(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(AssetBspAssociation::Table).to_owned())
            .await
    }
}
#[derive(Iden)]
pub(super) enum AssetBspAssociation {
    Table,
    AssetId,
    OrgId,
    BspId,
    CountryCode,
    ServiceType,
}
