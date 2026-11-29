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
        bigint brp_id FK
        varchar name
        char country_code UK
    }
    asset_bsp_association {
        bigint asset_id PK,FK
        bigint org_id FK
        bigint bsp_id FK
        char country_code PK,FK
        enum service_type FK
    }
    brp {
        bigint id PK
        bigint org_id FK,UK
        varchar name
        char country_code FK
    }
    bsp {
        bigint id PK
        bigint org_id FK,UK
        varchar name
        char country_code FK,UK
        enum service_type FK,UK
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
        bigint org_id FK
    }
    ancillary_market }o--|| country : "country_code"
    asset }o--|| brp : "brp_id, org_id"
    asset }o--o{ bsp : "[asset_bsp_association]"
    asset_bsp_association }o--|| asset : "asset_id, org_id, country_code"
    asset_bsp_association }o--|| bsp : "bsp_id, org_id, country_code, service_type"
    brp }o--|| country : "country_code"
    brp }o--|| organization : "org_id"
    bsp }o--|| ancillary_market : "country_code, service_type"
    bsp }o--|| organization : "org_id"
    user }o--|| organization : "org_id"
```
