use crate::m20261122_085906_create_organization::Organization;

use super::m20261122_130428_create_ancillary_market::{
    AncillaryMarket, AncillaryServiceType,
};
use sea_orm_migration::prelude::*;
pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20261122_191515_create_bsp"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Bsp::Table)
                    .col(
                        ColumnDef::new(Bsp::Id)
                            .big_integer()
                            .primary_key()
                            .auto_increment(),
                    )
                    .col(ColumnDef::new(Bsp::OrgId).big_integer().not_null())
                    .col(ColumnDef::new(Bsp::Name).string_len(256).not_null())
                    .col(ColumnDef::new(Bsp::CountryCode).char_len(3).not_null())
                    .col(
                        ColumnDef::new(Bsp::ServiceType)
                            .enumeration(
                                AncillaryServiceType::Type,
                                [
                                    AncillaryServiceType::Fcr,
                                    AncillaryServiceType::Afrr,
                                    AncillaryServiceType::AfrrFree,
                                ],
                            )
                            .not_null(),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .from(Bsp::Table, Bsp::OrgId)
                            .to(Organization::Table, Organization::Id)
                            .on_delete(ForeignKeyAction::Cascade),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .from(Bsp::Table, (Bsp::CountryCode, Bsp::ServiceType))
                            .to(
                                AncillaryMarket::Table,
                                (
                                    AncillaryMarket::CountryCode,
                                    AncillaryMarket::ServiceType,
                                ),
                            ),
                    )
                    .index(
                        Index::create()
                            .col(Bsp::Id)
                            .col(Bsp::OrgId)
                            .col(Bsp::CountryCode)
                            .col(Bsp::ServiceType)
                            .unique(),
                    )
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager.drop_table(Table::drop().table(Bsp::Table).to_owned()).await
    }
}

#[derive(Iden)]
pub(super) enum Bsp {
    Table,
    Id,
    OrgId,
    Name,
    CountryCode,
    ServiceType,
}
