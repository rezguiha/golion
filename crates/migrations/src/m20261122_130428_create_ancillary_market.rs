use super::m20261122_125338_create_country::Country;
use sea_orm_migration::{
    prelude::*, schema::pk_auto, sea_query::extension::postgres::Type,
};
pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20261122_130428_create_ancillary_market"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_type(
                Type::create()
                    .as_enum(AncillaryServiceType::Type)
                    .values([
                        AncillaryServiceType::Fcr,
                        AncillaryServiceType::Afrr,
                        AncillaryServiceType::AfrrFree,
                    ])
                    .to_owned(),
            )
            .await?;
        manager
            .create_table(
                Table::create()
                    .table(AncillaryMarket::Table)
                    .col(pk_auto(AncillaryMarket::Id).big_integer())
                    .col(ColumnDef::new(AncillaryMarket::CountryCode).char_len(3))
                    .col(ColumnDef::new(AncillaryMarket::ServiceType).enumeration(
                        AncillaryServiceType::Type,
                        [
                            AncillaryServiceType::Fcr,
                            AncillaryServiceType::Afrr,
                            AncillaryServiceType::AfrrFree,
                        ],
                    ))
                    .index(
                        Index::create()
                            .col(AncillaryMarket::CountryCode)
                            .col(AncillaryMarket::ServiceType)
                            .unique(),
                    )
                    .foreign_key(
                        ForeignKey::create()
                            .from(AncillaryMarket::Table, AncillaryMarket::CountryCode)
                            .to(Country::Table, Country::Code),
                    )
                    .to_owned(),
            )
            .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager.drop_table(Table::drop().table(AncillaryMarket::Table).to_owned()).await
    }
}
#[derive(Iden)]
pub(super) enum AncillaryServiceType {
    #[iden = "ancillary_service_type"]
    Type,
    Fcr,
    Afrr,
    AfrrFree,
}

#[derive(Iden)]
pub(super) enum AncillaryMarket {
    Table,
    Id,
    CountryCode,
    ServiceType,
}
