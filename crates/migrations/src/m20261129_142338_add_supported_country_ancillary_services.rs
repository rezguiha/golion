use crate::m20261122_130428_create_ancillary_market::{
    AncillaryMarket, AncillaryServiceType,
};
use sea_orm_migration::prelude::*;
pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20261129_142338_add_supported_country_ancillary_services"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let insert = Query::insert()
            .into_table(AncillaryMarket::Table)
            .columns([AncillaryMarket::CountryCode, AncillaryMarket::ServiceType])
            .values_panic(["BEL".into(), "fcr".as_enum(AncillaryServiceType::Type)])
            .values_panic(["FRA".into(), "fcr".as_enum(AncillaryServiceType::Type)])
            .values_panic(["DEU".into(), "fcr".as_enum(AncillaryServiceType::Type)])
            .values_panic(["BEL".into(), "afrr_free".as_enum(AncillaryServiceType::Type)])
            .values_panic(["FRA".into(), "afrr_free".as_enum(AncillaryServiceType::Type)])
            .values_panic(["DEU".into(), "afrr_free".as_enum(AncillaryServiceType::Type)])
            .to_owned();
        manager.execute(insert).await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let delete = Query::delete()
            .from_table(AncillaryMarket::Table)
            .cond_where(
                Cond::any()
                    .add(
                        Expr::col(AncillaryMarket::CountryCode)
                            .is_in(["FRA", "BEL", "DEU"]),
                    )
                    .add(Expr::col(AncillaryMarket::ServiceType).is_in([
                        "fcr".as_enum(AncillaryServiceType::Type),
                        "afrr_free".as_enum(AncillaryServiceType::Type),
                    ])),
            )
            .to_owned();

        manager.execute(delete).await?;
        Ok(())
    }
}
