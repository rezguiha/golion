use super::m20261122_085906_create_organization::Organization;
use sea_orm_migration::prelude::*;
pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20261122_114741_create_user"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(User::Table)
                    .col(
                        ColumnDef::new(User::Id)
                            .big_integer()
                            .auto_increment()
                            .not_null()
                            .primary_key(),
                    )
                    .col(
                        ColumnDef::new(User::UserName)
                            .string_len(256)
                            .not_null()
                            .unique_key(),
                    )
                    .col(ColumnDef::new(User::OrgId).big_integer().not_null())
                    .foreign_key(
                        ForeignKey::create()
                            .from(User::Table, User::OrgId)
                            .to(Organization::Table, Organization::Id)
                            .on_delete(ForeignKeyAction::Cascade),
                    )
                    .to_owned(),
            )
            .await?;
        // Insert root user.
        let insert = Query::insert()
            .into_table(User::Table)
            .columns([User::Id, User::OrgId, User::UserName])
            .values_panic([0.into(), 0.into(), "root".into()])
            .values_panic([1.into(), 1.into(), "demo_user".into()])
            .to_owned();
        manager.execute(insert).await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager.drop_table(Table::drop().table(User::Table).to_owned()).await
    }
}
#[allow(clippy::enum_variant_names)] // rule does not make sense for field name "username"
#[derive(Iden)]
pub(super) enum User {
    Table,
    Id,
    UserName,
    OrgId,
}
