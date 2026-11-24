use super::m20261122_085906_create_organization::Organization;
use super::m20261122_125338_create_country::Country;
use sea_orm_migration::prelude::*;
pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20261123_094738_create_brp"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Brp::Table)
                    .col(
                        ColumnDef::new(Brp::Id)
                            .big_integer()
                            .primary_key()
                            .auto_increment(),
                    )
                    .col(ColumnDef::new(Brp::OrgId).big_integer().not_null())
                    .col(ColumnDef::new(Brp::Name).string_len(256).not_null())
                    .col(ColumnDef::new(Brp::CountryCode).char_len(3).not_null())
                    .foreign_key(
                        ForeignKey::create()
                            .from(Brp::Table, Brp::CountryCode)
                            .to(Country::Table, Country::Code)
                            .on_delete(ForeignKeyAction::Restrict),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .from(Brp::Table, Brp::OrgId)
                            .to(Organization::Table, Organization::Id)
                            .on_delete(ForeignKeyAction::Cascade),
                    )
                    .index(Index::create().col(Brp::Id).col(Brp::OrgId).unique())
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager.drop_table(Table::drop().table(Brp::Table).to_owned()).await
    }
}

#[derive(Iden)]
pub(super) enum Brp {
    Table,
    Id,
    OrgId,
    Name,
    CountryCode,
}
