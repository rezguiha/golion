use crate::m20261122_125338_create_country::Country;
use sea_orm_migration::prelude::*;
pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20261129_135256_add_more_supported_countries"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let insert = Query::insert()
            .into_table(Country::Table)
            .columns([Country::Code])
            .values_panic(["BEL".into()])
            .values_panic(["DEU".into()])
            .values_panic(["ESP".into()])
            .values_panic(["ITA".into()])
            .to_owned();
        manager.execute(insert).await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let delete = Query::delete()
            .from_table(Country::Table)
            .and_where(
                (Country::Table, Country::Code)
                    .into_column_ref()
                    .is_in(["BEL", "DEU", "ESP", "ITA"]),
            )
            .to_owned();

        manager.execute(delete).await?;
        Ok(())
    }
}
