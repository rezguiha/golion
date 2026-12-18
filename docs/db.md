# Database Schema.

```mermaid
erDiagram
    ancillary_market {
        bigint id PK
        char country_code FK,UK
        enum service_type UK
    }
    asset {
        bigint id PK
        bigint org_id FK,UK
        varchar name
        char country_code UK
        timestamptz created_at
        bigint created_by FK
        timestamptz closed_at
        bigint closed_by FK
    }
    asset_brp_association {
        bigint id PK
        bigint asset_id FK
        bigint org_id FK
        bigint brp_id FK
        char country_code FK
        timestamptz created_at
        bigint created_by FK
        timestamptz valid_from
        timestamptz valid_to
        timestamptz closed_at
        bigint closed_by FK
    }
    asset_bsp_association {
        bigint asset_id FK
        bigint org_id FK
        bigint bsp_id FK
        char country_code FK
        enum service_type FK
        timestamptz created_at
        bigint created_by FK
        bigint id PK
        timestamptz valid_from
        timestamptz valid_to
        timestamptz closed_at
        bigint closed_by FK
    }
    brp {
        bigint id PK
        bigint org_id FK,UK
        varchar name
        char country_code FK,UK
        timestamptz created_at
        bigint created_by FK
        timestamptz closed_at
        bigint closed_by FK
    }
    bsp {
        bigint id PK
        bigint org_id FK,UK
        varchar name
        char country_code FK,UK
        enum service_type FK,UK
        timestamptz created_at
        bigint created_by FK
        timestamptz closed_at
        bigint closed_by FK
    }
    country {
        char code PK
    }
    organization {
        bigint id PK
        varchar name
    }
    user {
        bigint id PK
        varchar user_name UK
        bigint org_id FK,UK
    }
    ancillary_market }o--|| country : "country_code"
    asset }o--|| user : "closed_by, org_id"
    asset }o--|| user : "created_by, org_id"
    asset_brp_association }o--|| asset : "asset_id, org_id, country_code"
    asset_brp_association }o--|| brp : "brp_id, org_id, country_code"
    asset_brp_association }o--|| user : "closed_by, org_id"
    asset_brp_association }o--|| user : "created_by, org_id"
    asset_bsp_association }o--|| asset : "asset_id, org_id, country_code"
    asset_bsp_association }o--|| bsp : "bsp_id, org_id, country_code, service_type"
    asset_bsp_association }o--|| user : "closed_by, org_id"
    asset_bsp_association }o--|| user : "created_by, org_id"
    brp }o--|| country : "country_code"
    brp }o--|| organization : "org_id"
    brp }o--|| user : "closed_by, org_id"
    brp }o--|| user : "created_by, org_id"
    bsp }o--|| ancillary_market : "country_code, service_type"
    bsp }o--|| organization : "org_id"
    bsp }o--|| user : "closed_by, org_id"
    bsp }o--|| user : "created_by, org_id"
    user }o--|| organization : "org_id"
```
