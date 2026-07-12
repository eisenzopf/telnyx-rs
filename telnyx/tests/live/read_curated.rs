//! S0 curated reads: one production check per curated module, ported from
//! the original live_smoke.rs onto the tiered harness. Read-only by class;
//! tolerant of unprovisioned products, never of decode failures.

use futures_util::TryStreamExt;

#[tokio::test]
#[ignore = "live API; requires TELNYX_TEST_API_KEY"]
async fn balance_is_reachable_and_request_id_header_is_confirmed() {
    let Some(ctx) = crate::harness::require_read().await else {
        return;
    };
    let client = &ctx.client;
    let raw = client
        .get::<serde_json::Value>("/balance")
        .send_raw()
        .await
        .expect("GET /balance should succeed with a valid key");
    assert!(raw.status.is_success());
    // Empirically confirms the request-id header candidates in transport.rs.
    if raw.request_id.is_none() {
        eprintln!(
            "note: no request-id header matched; headers seen: {:?}",
            raw.headers.keys().map(|k| k.as_str()).collect::<Vec<_>>()
        );
    }
}

#[tokio::test]
#[ignore = "live API; requires TELNYX_TEST_API_KEY"]
async fn phone_numbers_list_parses() {
    let Some(ctx) = crate::harness::require_read().await else {
        return;
    };
    let client = &ctx.client;
    let page = client
        .phone_numbers()
        .list(telnyx::numbers::ListPhoneNumbersParams {
            page_size: Some(5),
            ..Default::default()
        })
        .await
        .expect("list phone numbers");
    eprintln!("{} number(s) on page 1", page.data.len());
}

#[tokio::test]
#[ignore = "live API; requires TELNYX_TEST_API_KEY"]
async fn messaging_profiles_stream_parses() {
    let Some(ctx) = crate::harness::require_read().await else {
        return;
    };
    let client = &ctx.client;
    let profiles: Vec<_> = client
        .messaging_profiles()
        .list_stream(Default::default())
        .try_collect()
        .await
        .expect("stream messaging profiles");
    eprintln!("{} messaging profile(s)", profiles.len());
}

#[tokio::test]
#[ignore = "live API; requires TELNYX_TEST_API_KEY"]
async fn available_numbers_search_parses() {
    let Some(ctx) = crate::harness::require_read().await else {
        return;
    };
    let client = &ctx.client;
    let found = client
        .available_phone_numbers()
        .list(telnyx::numbers::SearchAvailablePhoneNumbersParams {
            filter_limit: Some(3),
            ..telnyx::numbers::SearchAvailablePhoneNumbersParams::in_country(
                "US",
                [telnyx::numbers::NumberFeatureName::Sms],
            )
        })
        .await
        .expect("search available numbers");
    eprintln!("search returned {} candidate(s)", found.data.len());
}

#[tokio::test]
#[ignore = "live API; requires TELNYX_TEST_API_KEY"]
async fn connections_list_parses() {
    let Some(ctx) = crate::harness::require_read().await else {
        return;
    };
    let client = &ctx.client;
    let page = client
        .credential_connections()
        .list(Default::default())
        .await
        .expect("list credential connections");
    eprintln!("{} credential connection(s) on page 1", page.data.len());
}

// ------------------------------------------------------------------------
// Full-module read-only sweep: one cheap list/read per product area, so
// every module's response models get checked against production.
// ------------------------------------------------------------------------

#[tokio::test]
#[ignore = "live API; requires TELNYX_TEST_API_KEY"]
async fn number_orders_list_parses() {
    let Some(ctx) = crate::harness::require_read().await else {
        return;
    };
    let client = &ctx.client;
    let page = client
        .number_orders()
        .list(Default::default())
        .await
        .expect("list number orders");
    eprintln!("{} number order(s) on page 1", page.data.len());
}

#[tokio::test]
#[ignore = "live API; requires TELNYX_TEST_API_KEY"]
async fn conferences_list_parses() {
    let Some(ctx) = crate::harness::require_read().await else {
        return;
    };
    let client = &ctx.client;
    let page = client
        .conferences()
        .list(Default::default())
        .await
        .expect("list conferences");
    eprintln!("{} conference(s) on page 1", page.data.len());
}

#[tokio::test]
#[ignore = "live API; requires TELNYX_TEST_API_KEY"]
async fn call_control_applications_list_parses() {
    let Some(ctx) = crate::harness::require_read().await else {
        return;
    };
    let client = &ctx.client;
    let page = client
        .call_control_applications()
        .list(Default::default())
        .await
        .expect("list call control applications");
    eprintln!("{} call control application(s) on page 1", page.data.len());
}

#[tokio::test]
#[ignore = "live API; requires TELNYX_TEST_API_KEY"]
async fn outbound_voice_profiles_list_parses() {
    let Some(ctx) = crate::harness::require_read().await else {
        return;
    };
    let client = &ctx.client;
    let page = client
        .outbound_voice_profiles()
        .list(Default::default())
        .await
        .expect("list outbound voice profiles");
    eprintln!("{} outbound voice profile(s) on page 1", page.data.len());
}

#[tokio::test]
#[ignore = "live API; requires TELNYX_TEST_API_KEY"]
async fn telephony_credentials_list_parses() {
    let Some(ctx) = crate::harness::require_read().await else {
        return;
    };
    let client = &ctx.client;
    let page = client
        .telephony_credentials()
        .list(Default::default())
        .await
        .expect("list telephony credentials");
    eprintln!("{} telephony credential(s) on page 1", page.data.len());
}

#[tokio::test]
#[ignore = "live API; requires TELNYX_TEST_API_KEY"]
async fn verify_profiles_list_parses() {
    let Some(ctx) = crate::harness::require_read().await else {
        return;
    };
    let client = &ctx.client;
    let page = client
        .verify_profiles()
        .list(Default::default())
        .await
        .expect("list verify profiles");
    eprintln!("{} verify profile(s) on page 1", page.data.len());
}

#[tokio::test]
#[ignore = "live API; requires TELNYX_TEST_API_KEY"]
async fn lookup_of_an_owned_number_parses() {
    let Some(ctx) = crate::harness::require_read().await else {
        return;
    };
    let client = &ctx.client;
    // Free-tier lookup (no billed data sets) against a number we own, when
    // the account has one.
    let owned = client
        .phone_numbers()
        .list(telnyx::numbers::ListPhoneNumbersParams {
            page_size: Some(1),
            ..Default::default()
        })
        .await
        .expect("list owned numbers");
    let Some(number) = owned.data.first().and_then(|n| n.phone_number.clone()) else {
        eprintln!("account owns no numbers — skipping lookup");
        return;
    };
    let info = client
        .number_lookup()
        .lookup(&number, [])
        .await
        .expect("basic number lookup");
    eprintln!(
        "lookup of {number}: country {:?}",
        info.country_code.as_deref()
    );
}

#[tokio::test]
#[ignore = "live API; requires TELNYX_TEST_API_KEY"]
async fn detail_records_search_parses() {
    let Some(ctx) = crate::harness::require_read().await else {
        return;
    };
    let client = &ctx.client;
    let page = client
        .detail_records()
        .list(telnyx::reporting::ListDetailRecordsParams {
            filter_date_range: Some("last_7_days".into()),
            page_size: Some(5),
            ..telnyx::reporting::ListDetailRecordsParams::of_type(
                telnyx::reporting::DetailRecordType::Messaging,
            )
        })
        .await
        .expect("search detail records");
    eprintln!("{} detail record(s)", page.data.len());
}

#[tokio::test]
#[ignore = "live API; requires TELNYX_TEST_API_KEY"]
async fn faxes_list_parses() {
    let Some(ctx) = crate::harness::require_read().await else {
        return;
    };
    let client = &ctx.client;
    let page = client
        .faxes()
        .list(Default::default())
        .await
        .expect("list faxes");
    eprintln!("{} fax(es) on page 1", page.data.len());
}

#[tokio::test]
#[ignore = "live API; requires TELNYX_TEST_API_KEY"]
async fn texml_applications_list_parses() {
    let Some(ctx) = crate::harness::require_read().await else {
        return;
    };
    let client = &ctx.client;
    let page = client
        .texml_applications()
        .list(Default::default())
        .await
        .expect("list texml applications");
    eprintln!("{} TeXML application(s) on page 1", page.data.len());
}

#[tokio::test]
#[ignore = "live API; requires TELNYX_TEST_API_KEY"]
async fn media_list_parses() {
    let Some(ctx) = crate::harness::require_read().await else {
        return;
    };
    let client = &ctx.client;
    let page = client.media().list().await.expect("list media");
    eprintln!("{} stored media object(s)", page.data.len());
}

#[tokio::test]
#[ignore = "live API; requires TELNYX_TEST_API_KEY"]
async fn porting_orders_list_parses() {
    let Some(ctx) = crate::harness::require_read().await else {
        return;
    };
    let client = &ctx.client;
    if let Some(page) = crate::harness::ok_or_unprovisioned(
        "list porting orders",
        client.porting_orders().list(Default::default()).await,
    ) {
        eprintln!("{} porting order(s) on page 1", page.data.len());
    }
}

#[tokio::test]
#[ignore = "live API; requires TELNYX_TEST_API_KEY"]
async fn portouts_list_parses() {
    let Some(ctx) = crate::harness::require_read().await else {
        return;
    };
    let client = &ctx.client;
    if let Some(page) = crate::harness::ok_or_unprovisioned(
        "list portouts",
        client.portouts().list(Default::default()).await,
    ) {
        eprintln!("{} portout(s) on page 1", page.data.len());
    }
}

#[tokio::test]
#[ignore = "live API; requires TELNYX_TEST_API_KEY"]
async fn hosted_number_orders_list_parses() {
    let Some(ctx) = crate::harness::require_read().await else {
        return;
    };
    let client = &ctx.client;
    if let Some(page) = crate::harness::ok_or_unprovisioned(
        "hosted number orders",
        client
            .messaging_hosted_number_orders()
            .list(Default::default())
            .await,
    ) {
        eprintln!("{} hosted number order(s) on page 1", page.data.len());
    }
}

#[tokio::test]
#[ignore = "live API; requires TELNYX_TEST_API_KEY"]
async fn tendlc_brands_list_parses() {
    let Some(ctx) = crate::harness::require_read().await else {
        return;
    };
    let client = &ctx.client;
    if let Some(page) =
        crate::harness::ok_or_unprovisioned("10DLC brands", client.tendlc_brands().list().await)
    {
        eprintln!(
            "{} brand(s) (total {:?})",
            page.records.len(),
            page.total_records
        );
    }
}

#[tokio::test]
#[ignore = "live API; requires TELNYX_TEST_API_KEY"]
async fn sim_cards_list_parses() {
    let Some(ctx) = crate::harness::require_read().await else {
        return;
    };
    let client = &ctx.client;
    if let Some(page) = crate::harness::ok_or_unprovisioned(
        "SIM cards",
        client.sim_cards().list(Default::default()).await,
    ) {
        eprintln!("{} SIM card(s) on page 1", page.data.len());
    }
}

#[tokio::test]
#[ignore = "live API; requires TELNYX_TEST_API_KEY"]
async fn sim_card_groups_list_parses() {
    let Some(ctx) = crate::harness::require_read().await else {
        return;
    };
    let client = &ctx.client;
    if let Some(page) = crate::harness::ok_or_unprovisioned(
        "SIM card groups",
        client.sim_card_groups().list(Default::default()).await,
    ) {
        eprintln!("{} SIM card group(s) on page 1", page.data.len());
    }
}

#[tokio::test]
#[ignore = "live API; requires TELNYX_TEST_API_KEY"]
async fn ai_models_list_parses() {
    let Some(ctx) = crate::harness::require_read().await else {
        return;
    };
    let client = &ctx.client;
    let models = client.ai().models().await.expect("list AI models");
    eprintln!("{} AI model(s) available", models.data.len());
    assert!(
        !models.data.is_empty(),
        "the AI model catalog should never be empty"
    );
}
