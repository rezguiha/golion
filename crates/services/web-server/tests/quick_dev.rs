use anyhow::Result;
use chrono::Utc;
use jiff::RoundMode::Expand;
use jiff::TimestampRound;
use jiff::{SignedDuration, ToSpan, Unit, civil::date};
use lib_contract::market::choice::{AncillaryChoice, WholesaleChoice};
use lib_contract::market::commitments::{AncillaryCommitment, WholesaleCommitment};
use lib_contract::market::revenue::{AncillaryRevenue, WholesaleRevenue};
use lib_contract::optimization::input::OptimizationInput;
use lib_contract::optimization::output::BessStateOutput;
use lib_contract::perimeter::{reserve::ReservePerimeter, wholesale::BrpPerimeter};
use lib_contract::{
    asset::{
        availability::StorageAvailability,
        core::{AssetData, BessData},
        specifications::BessSpecs,
        throughput::{BidirectionalThroughputContract, ThroughputData},
    },
    market::series::MarketSeries,
};
use lib_core::entity::sea_orm_active_enums::AncillaryServiceType;
use lib_core::model::asset::AssetForCreate;
use lib_core::model::brp::BrpForCreate;
use lib_core::model::bsp::BspForCreate;
use lib_domain::countries::Countries;
use lib_domain::market::market_type::{
    CapacityAncillaryMarketType, EnergyAncillaryMarketType, WholesaleMarketType,
};
use lib_domain::temporal::grid::RegularTimeGrid;
use lib_domain::temporal::step::Step;
use serde_json::json;
use uuid::Uuid;
const NB_ASSETS: u8 = 10;
const NB_BRP: u8 = 2;
const NB_BSP: u8 = 3;
// region: Helpers Optimization
fn create_bess_asset(asset_id: Uuid, grid: &RegularTimeGrid) -> AssetData {
    let availability = grid
        .iter()
        .map(|t| {
            StorageAvailability::builder()
                .start_at(t)
                .max_charge_power(20_000.0)
                .max_discharge_power(20_000.0)
                .max_usable_energy(100_000.0)
                .build()
        })
        .collect();
    let past_grid = RegularTimeGrid::try_new_start_end(
        grid.start() - 24.hours(),
        grid.step(),
        grid.start(),
    )
    .unwrap();
    let throughput = ThroughputData::Bidirectional(
        past_grid
            .iter()
            .map(|t| {
                BidirectionalThroughputContract::builder()
                    .start_at(t)
                    .charged_energy(0.0)
                    .discharged_energy(0.0)
                    .build()
            })
            .collect(),
    );
    AssetData::Bess(
        BessData::builder()
            .availability(availability)
            .throughput(throughput)
            .initial_soc(50_000.0)
            .specs(
                BessSpecs::builder()
                    .throughput_penalty(0.0)
                    .max_rolling_cycles(1.0)
                    .build(),
            )
            .asset_id(asset_id)
            .current_state(
                BessStateOutput::builder()
                    .dispatch(1.0)
                    .ancillary_downward(1.0)
                    .ancillary_upward(1.0)
                    .soc(50_000.0)
                    .start_at(grid.start() - grid.step().span())
                    .build(),
            )
            .build(),
    )
}

fn create_wholesale_market_revenue(
    market: WholesaleChoice,
    grid: &RegularTimeGrid,
    ref_sell_price: f64,
    ref_buy_price: f64,
) -> MarketSeries<WholesaleChoice, WholesaleRevenue> {
    MarketSeries {
        market,
        values: grid
            .iter()
            .map(|t| WholesaleRevenue::SimplifiedWholesaleRevenue {
                start_at: t,
                sell_price: ref_sell_price,
                buy_price: ref_buy_price,
            })
            .collect(),
    }
}
fn create_wholesale_commitment(
    market: WholesaleMarketType,
    grid: &RegularTimeGrid,
    net_position: f64,
) -> MarketSeries<WholesaleMarketType, WholesaleCommitment> {
    MarketSeries {
        market,
        values: grid
            .iter()
            .map(|t| {
                WholesaleCommitment::builder()
                    .start_at(t)
                    .net_position(net_position)
                    .build()
            })
            .collect(),
    }
}

fn create_ancillary_revenue(
    market: AncillaryChoice,
    grid: &RegularTimeGrid,
    upward_price: f64,
    downward_price: f64,
) -> MarketSeries<AncillaryChoice, AncillaryRevenue> {
    MarketSeries {
        market,
        values: grid
            .iter()
            .map(|t| AncillaryRevenue::SimplifiedAncillaryRevenue {
                start_at: t,
                sell_revenue: upward_price,
                buy_revenue: downward_price,
            })
            .collect(),
    }
}
// endregion: Helpers Optimization
/// Temporary simple test of sending assetdata as a payload
/// on optimize endpoint.
#[tokio::test]
async fn test_optimize_bess() -> Result<()> {
    let hc = httpc_test::new_client("http://127.0.0.1:8080")?;
    // Test Optimize Endpoint
    let start_zoned = date(2026, 10, 11).at(7, 30, 0, 0).in_tz("Europe/Brussels")?;

    let start = start_zoned
        .timestamp()
        .round(TimestampRound::new().smallest(Unit::Minute).increment(15).mode(Expand))?;
    let end =
        start_zoned.tomorrow().and_then(|dt| dt.end_of_day())?.timestamp().round(
            TimestampRound::new().smallest(Unit::Minute).increment(15).mode(Expand),
        )?;
    let step = Step::try_from(15.minutes()).unwrap();
    let grid = RegularTimeGrid::try_new_start_end(start, step, end).unwrap();

    // Fixed ids, in disjoint ranges per kind, so the model reaches HiGHS in the
    // same order on every run.
    let asset_ids: Vec<Uuid> =
        (1..=NB_ASSETS).map(|i| Uuid::from_u128(u128::from(i))).collect();
    let brp_ids: Vec<Uuid> =
        (1..=NB_BRP).map(|i| Uuid::from_u128(1_000 + u128::from(i))).collect();
    let bsp_ids: Vec<Uuid> =
        (1..=NB_BSP).map(|i| Uuid::from_u128(2_000 + u128::from(i))).collect();
    let asset_brp: Vec<(Uuid, Uuid)> =
        asset_ids.iter().copied().zip(brp_ids.iter().copied().cycle()).collect();
    let asset_bsp: Vec<(Uuid, Uuid)> =
        asset_ids.iter().copied().zip(bsp_ids.iter().copied().cycle()).collect();

    let brp_perimeters = brp_ids
        .iter()
        .map(|brp_id| {
            let wholesale_market_choices = vec![WholesaleChoice {
                market: WholesaleMarketType::IntradayContinuous,
                product_step: SignedDuration::from_mins(15),
            }];
            let wholesale_commitments = vec![
                create_wholesale_commitment(
                    WholesaleMarketType::IntradayAuction1,
                    &grid,
                    1000.0,
                ),
                create_wholesale_commitment(
                    WholesaleMarketType::SpotDayAhead,
                    &grid,
                    -1500.0,
                ),
            ];

            let composition = asset_brp
                .iter()
                .filter(|(_, owner)| owner == brp_id)
                .map(|&(asset_id, _)| asset_id)
                .collect();

            BrpPerimeter {
                id: *brp_id,
                composition,
                markets: wholesale_market_choices,
                commitments: wholesale_commitments,
            }
        })
        .collect::<Vec<_>>();

    let wholesale_revenues = vec![create_wholesale_market_revenue(
        WholesaleChoice {
            market: WholesaleMarketType::IntradayContinuous,
            product_step: SignedDuration::from_mins(15),
        },
        &grid,
        75.0,
        80.0,
    )];

    let assets: Vec<AssetData> =
        asset_ids.iter().map(|asset_id| create_bess_asset(*asset_id, &grid)).collect();

    let ancillary_markets = [
        AncillaryChoice { market: EnergyAncillaryMarketType::AfrrFree.into() },
        AncillaryChoice { market: CapacityAncillaryMarketType::Fcr.into() },
    ];
    let reserve_perimeters = ancillary_markets
        .iter()
        .flat_map(|market| {
            bsp_ids.iter().map(|bsp_id| {
                let reserve_commitments: Vec<AncillaryCommitment> = grid
                    .iter()
                    .map(|t| {
                        AncillaryCommitment::builder()
                            .start_at(t)
                            .upward_power(0.0)
                            .downward_power(2000.0)
                            .build()
                    })
                    .collect();
                let composition = asset_bsp
                    .iter()
                    .filter(|(_, owner)| owner == bsp_id)
                    .map(|&(asset_id, _)| asset_id)
                    .collect();

                ReservePerimeter::builder()
                    .id(*bsp_id)
                    .market(*market)
                    .composition(composition)
                    .commitments(reserve_commitments)
                    .activation_window(30.minutes().try_into().unwrap())
                    .upward_expected_activation_ratio(0.333)
                    .downward_expected_activation_ratio(0.333)
                    .build()
            })
        })
        .collect::<Vec<_>>();
    let ancillary_revenues = ancillary_markets
        .iter()
        .map(|market| create_ancillary_revenue(*market, &grid, 15.0, 15.0))
        .collect();
    let input = OptimizationInput {
        optimization_start_at: start,
        optimization_end_at: end,
        optimization_step: SignedDuration::from_mins(15),
        country: Countries::FR,
        assets,
        brp_perimeters,
        reserve_perimeters,
        ancillary_revenues,
        wholesale_revenues,
    };

    hc.do_post("/optimize", serde_json::to_value(input)?).await?.print().await?;

    Ok(())
}

// region: Helpers Crud

async fn seed_brp(
    name: impl Into<String>,
    country_code: impl Into<String>,
) -> Result<i64> {
    let hc = httpc_test::new_client("http://127.0.0.1:8080")?;
    let brp_c = BrpForCreate { country_code: country_code.into(), name: name.into() };
    let result = hc.do_post("/brps", serde_json::to_value(brp_c)?).await?;
    result.print().await?;
    Ok(result.json_body_as()?)
}

async fn seed_bsp(
    name: impl Into<String>,
    country_code: impl Into<String>,
    service_type: AncillaryServiceType,
) -> Result<i64> {
    let hc = httpc_test::new_client("http://127.0.0.1:8080")?;
    let bsp_c = BspForCreate {
        country_code: country_code.into(),
        name: name.into(),
        service_type,
    };
    let result = hc.do_post("/bsps", serde_json::to_value(bsp_c)?).await?;
    result.print().await?;
    Ok(result.json_body_as()?)
}
async fn seed_asset(
    name: impl Into<String>,
    country_code: impl Into<String>,
) -> Result<i64> {
    let hc = httpc_test::new_client("http://127.0.0.1:8080")?;
    let asset_c = AssetForCreate { country_code: country_code.into(), name: name.into() };
    let result = hc.do_post("/assets", serde_json::to_value(asset_c)?).await?;
    result.print().await?;
    Ok(result.json_body_as()?)
}
// endregion: Helpers Crud
#[tokio::test]
async fn test_brp_crud() -> Result<()> {
    let hc = httpc_test::new_client("http://127.0.0.1:8080")?;
    let brp_id = seed_brp("test_brp_quick_dev", "FRA").await?;
    hc.do_get(&format!("/brps/{brp_id:?}")).await?.print().await?;
    let result = hc.do_delete(&format!("/brps/{brp_id:?}")).await?;
    result.print().await?;
    let result = hc.do_get("/brps").await?;
    result.print().await?;
    Ok(())
}

#[tokio::test]
async fn test_asset_crud() -> Result<()> {
    let hc = httpc_test::new_client("http://127.0.0.1:8080")?;
    let asset_id = seed_asset("test_asset_quick_dev", "FRA").await?;
    hc.do_get(&format!("/assets/{asset_id:?}")).await?.print().await?;
    let result = hc.do_delete(&format!("/assets/{asset_id:?}")).await?;
    result.print().await?;
    let result = hc.do_get("/assets").await?;
    result.print().await?;
    Ok(())
}

#[tokio::test]
async fn test_bsp_crud() -> Result<()> {
    let hc = httpc_test::new_client("http://127.0.0.1:8080")?;
    let bsp_id = seed_bsp("test_bsp_quick_dev", "FRA", AncillaryServiceType::Fcr).await?;
    hc.do_get(&format!("/bsps/{bsp_id:?}")).await?.print().await?;
    let result = hc.do_delete(&format!("/bsps/{bsp_id:?}")).await?;
    result.print().await?;
    let result = hc.do_get("/bsps").await?;
    result.print().await?;
    Ok(())
}

#[tokio::test]
async fn test_bsp_asset_association() -> Result<()> {
    let hc = httpc_test::new_client("http://127.0.0.1:8080")?;
    let bsp_id = seed_bsp(
        "test_bsp_asset_association_quick_dev",
        "FRA",
        AncillaryServiceType::Fcr,
    )
    .await?;
    let asset_id = seed_asset("test_bsp_asset_association_quick_dev", "FRA").await?;

    hc.do_put(
        &format!("/bsps/{bsp_id:?}/assets/{asset_id:?}"),
        json!({"valid_from":Utc::now(),"valid_to": null}),
    )
    .await?;
    hc.do_get(&format!("/bsps/{bsp_id:?}/assets/{asset_id:?}")).await?.print().await?;
    hc.do_delete(&format!("/bsps/{bsp_id:?}/assets/{asset_id:?}")).await?;
    hc.do_get(&format!("/bsps/{bsp_id:?}/assets")).await?.print().await?;
    // Clean up
    hc.do_delete(&format!("/assets/{asset_id:?}")).await?;
    hc.do_delete(&format!("/bsps/{bsp_id:?}")).await?;
    Ok(())
}
