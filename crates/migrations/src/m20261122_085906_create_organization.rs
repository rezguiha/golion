use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Organization::Table)
                    .col(
                        ColumnDef::new(Organization::Id)
                            .big_integer()
                            .auto_increment()
                            .primary_key()
                            .not_null(),
                    )
                    .col(ColumnDef::new(Organization::Name).string_len(256).not_null())
                    .to_owned(),
            )
            .await?;
        let insert = Query::insert()
            .into_table(Organization::Table)
            .columns([Organization::Id, Organization::Name])
            .values_panic([0.into(), "root".into()])
            .values_panic([1.into(), "demo_org".into()])
            .to_owned();
        manager.execute(insert).await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager.drop_table(Table::drop().table(Organization::Table).to_owned()).await
    }
}

#[derive(Iden)]
pub(super) enum Organization {
    Table,
    Id,
    Name,
}
