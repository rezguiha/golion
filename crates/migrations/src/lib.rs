pub use sea_orm_migration::prelude::*;

mod m20261122_085906_create_organization;
mod m20261122_114741_create_user;
mod m20261122_125338_create_country;
mod m20261122_130428_create_ancillary_market;
mod m20261122_191515_create_bsp;
mod m20261123_094738_create_brp;
mod m20261123_152956_create_asset;
mod m20261123_162219_create_asset_bsp_association;
mod m20261129_135256_add_more_supported_countries;
mod m20261129_142338_add_supported_country_ancillary_services;
mod m20261204_152931_add_creation_information;
mod m20261210_184458_separate_brp_from_asset;
mod m20261211_134835_add_tenant_table_historization;
mod m20261212_083547_add_soft_delete;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20261122_085906_create_organization::Migration),
            Box::new(m20261122_114741_create_user::Migration),
            Box::new(m20261122_125338_create_country::Migration),
            Box::new(m20261122_130428_create_ancillary_market::Migration),
            Box::new(m20261122_191515_create_bsp::Migration),
            Box::new(m20261123_094738_create_brp::Migration),
            Box::new(m20261123_152956_create_asset::Migration),
            Box::new(m20261123_162219_create_asset_bsp_association::Migration),
            Box::new(m20261129_135256_add_more_supported_countries::Migration),
            Box::new(
                m20261129_142338_add_supported_country_ancillary_services::Migration,
            ),
            Box::new(m20261204_152931_add_creation_information::Migration),
            Box::new(m20261210_184458_separate_brp_from_asset::Migration),
            Box::new(m20261211_134835_add_tenant_table_historization::Migration),
            Box::new(m20261212_083547_add_soft_delete::Migration),
        ]
    }
}
