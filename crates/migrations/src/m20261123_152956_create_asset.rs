use sea_orm_migration::prelude::*;

use crate::m20261123_094738_create_brp::Brp;

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20261123_152956_create_asset"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Asset::Table)
                    .col(
                        ColumnDef::new(Asset::Id)
                            .big_integer()
                            .primary_key()
                            .auto_increment(),
                    )
                    .col(ColumnDef::new(Asset::OrgId).big_integer().not_null())
                    .col(ColumnDef::new(Asset::BrpId).big_integer().not_null())
                    .col(ColumnDef::new(Asset::Name).string_len(256).not_null())
                    .col(ColumnDef::new(Asset::CountryCode).char_len(3).not_null())
                    .foreign_key(
                        ForeignKey::create()
                            .from(Asset::Table, (Asset::BrpId, Asset::OrgId))
                            .to(Brp::Table, (Brp::Id, Brp::OrgId)),
                    )
                    .index(
                        Index::create()
                            .col(Asset::Id)
                            .col(Asset::OrgId)
                            .col(Asset::CountryCode)
                            .unique(),
                    )
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager.drop_table(Table::drop().table(Asset::Table).to_owned()).await
    }
}

#[derive(Iden)]
pub(super) enum Asset {
    Table,
    Id,
    OrgId,
    BrpId,
    Name,
    CountryCode,
}
