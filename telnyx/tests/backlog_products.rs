//! 10DLC, hosted numbers, porting, wireless, and AI.

mod common;

use serde_json::{Value, json};
use telnyx::ai::{ChatCompletionParams, ChatMessage};
use telnyx::messaging::{
    CreateHostedNumberOrderParams, PhoneNumberCampaignParams, TendlcBrandParams,
};
use telnyx::porting::{CreatePortingOrderParams, ListPortingOrdersParams};
use telnyx::wireless::{ListSimCardsParams, SimCardGroupParams, SimCardStatusValue};
use wiremock::matchers::{body_json, method, path, query_param};
use wiremock::{Mock, ResponseTemplate};

#[tokio::test]
async fn tendlc_brand_create_uses_camel_case_and_bare_body() {
    let (server, client) = common::start().await;
    Mock::given(method("POST"))
        .and(path("/10dlc/brand"))
        .and(body_json(json!({
            "entityType": "PRIVATE_PROFIT",
            "displayName": "Acme Corp",
            "country": "US",
            "email": "compliance@acme.example",
            "vertical": "TECHNOLOGY",
            "companyName": "Acme Corporation",
            "ein": "111111111"
        })))
        // 10DLC responses are bare TCR objects — no {"data": …} envelope.
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "brandId": "b_1", "tcrBrandId": "BABC123", "entityType": "PRIVATE_PROFIT",
            "displayName": "Acme Corp", "companyName": "Acme Corporation",
            "country": "US", "email": "compliance@acme.example",
            "vertical": "TECHNOLOGY", "status": "OK", "identityStatus": "VERIFIED",
            "webhookURL": "https://example.com/hooks"
        })))
        .expect(1)
        .mount(&server)
        .await;

    let brand = client
        .tendlc_brands()
        .create(TendlcBrandParams {
            company_name: Some("Acme Corporation".into()),
            ein: Some("111111111".into()),
            ..TendlcBrandParams::new(
                "PRIVATE_PROFIT",
                "Acme Corp",
                "US",
                "compliance@acme.example",
                "TECHNOLOGY",
            )
        })
        .await
        .unwrap();
    assert_eq!(brand.tcr_brand_id.as_deref(), Some("BABC123"));
    assert_eq!(brand.identity_status.as_deref(), Some("VERIFIED"));
    assert_eq!(
        brand.webhook_url.as_deref(),
        Some("https://example.com/hooks")
    );
}

#[tokio::test]
async fn tendlc_campaign_list_uses_records_envelope() {
    let (server, client) = common::start().await;
    Mock::given(method("GET"))
        .and(path("/10dlc/campaign"))
        .and(query_param("brandId", "b_1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "records": [{"campaignId": "c_1", "brandId": "b_1", "usecase": "2FA",
                         "status": "ACTIVE", "description": "login codes"}],
            "totalRecords": 1,
            "page": 1
        })))
        .expect(1)
        .mount(&server)
        .await;

    let page = client.tendlc_campaigns().list("b_1").await.unwrap();
    assert_eq!(page.total_records, Some(1));
    assert_eq!(page.records[0].usecase.as_deref(), Some("2FA"));
}

#[tokio::test]
async fn phone_number_campaign_assignment() {
    let (server, client) = common::start().await;
    Mock::given(method("POST"))
        .and(path("/10dlc/phone_number_campaigns"))
        .and(body_json(
            json!({"phoneNumber": "+13125550101", "campaignId": "c_1"}),
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "phoneNumber": "+13125550101", "campaignId": "c_1",
            "assignmentStatus": "IN_PROGRESS"
        })))
        .expect(1)
        .mount(&server)
        .await;

    let assignment = client
        .tendlc_phone_number_campaigns()
        .create(PhoneNumberCampaignParams::new("+13125550101", "c_1"))
        .await
        .unwrap();
    assert_eq!(assignment.assignment_status.as_deref(), Some("IN_PROGRESS"));
}

#[tokio::test]
async fn hosted_number_order_create() {
    let (server, client) = common::start().await;
    Mock::given(method("POST"))
        .and(path("/messaging_hosted_number_orders"))
        .and(body_json(json!({
            "phone_numbers": ["+13125550101"],
            "messaging_profile_id": "prof_1"
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {"record_type": "messaging_hosted_number_order", "id": "hno_1",
                     "status": "pending", "messaging_profile_id": "prof_1",
                     "phone_numbers": [{"phone_number": "+13125550101", "status": "pending"}]}
        })))
        .expect(1)
        .mount(&server)
        .await;

    let order = client
        .messaging_hosted_number_orders()
        .create(CreateHostedNumberOrderParams {
            messaging_profile_id: Some("prof_1".into()),
            ..CreateHostedNumberOrderParams::for_numbers(["+13125550101"])
        })
        .await
        .unwrap();
    assert_eq!(order.id.as_deref(), Some("hno_1"));
}

#[tokio::test]
async fn porting_order_create_returns_list_and_confirm_works() {
    let (server, client) = common::start().await;
    Mock::given(method("POST"))
        .and(path("/porting_orders"))
        .and(body_json(
            json!({"phone_numbers": ["+13125550101", "+13125550102"]}),
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{"record_type": "porting_order", "id": "po_1",
                      "status": {"value": "draft"}, "porting_phone_numbers_count": 2,
                      "support_key": "sr_1", "requirements_met": false,
                      "created_at": "2026-07-10T18:00:00.000000Z"}]
        })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/porting_orders/po_1/actions/confirm"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {"record_type": "porting_order", "id": "po_1",
                     "status": {"value": "in-process"}}
        })))
        .expect(1)
        .mount(&server)
        .await;

    let orders = client
        .porting_orders()
        .create(CreatePortingOrderParams::for_numbers([
            "+13125550101",
            "+13125550102",
        ]))
        .await
        .unwrap();
    assert_eq!(orders.data[0].id.as_deref(), Some("po_1"));
    assert_eq!(
        orders.data[0].status.as_ref().unwrap()["value"],
        json!("draft")
    );

    let confirmed = client.porting_orders().confirm("po_1").await.unwrap();
    assert_eq!(
        confirmed.status.as_ref().unwrap()["value"],
        json!("in-process")
    );
}

#[tokio::test]
async fn porting_list_filter_encoding() {
    let (server, client) = common::start().await;
    Mock::given(method("GET"))
        .and(path("/porting_orders"))
        .and(query_param("filter[status]", "in-process"))
        .and(query_param("include_phone_numbers", "true"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"data": [], "meta": {}})))
        .expect(1)
        .mount(&server)
        .await;

    client
        .porting_orders()
        .list(ListPortingOrdersParams {
            filter_status: Some("in-process".into()),
            include_phone_numbers: Some(true),
            ..Default::default()
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn sim_cards_list_and_enable() {
    let (server, client) = common::start().await;
    Mock::given(method("GET"))
        .and(path("/sim_cards"))
        .and(query_param("filter[status]", "enabled"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{"record_type": "sim_card", "id": "sim_1", "iccid": "89310410106543789301",
                      "msisdn": "+13125550199", "status": {"value": "enabled"},
                      "sim_card_group_id": "grp_1",
                      "data_limit": {"amount": "2048", "unit": "MB"},
                      "current_billing_period_consumed_data": {"amount": "12.5", "unit": "MB"}}],
            "meta": {"total_pages": 1, "total_results": 1, "page_number": 1, "page_size": 20}
        })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/sim_cards/sim_1/actions/enable"))
        .respond_with(ResponseTemplate::new(202).set_body_json(json!({
            "data": {"id": "act_1", "record_type": "sim_card_action", "action_type": "enable",
                     "status": {"value": "in-progress"}}
        })))
        .expect(1)
        .mount(&server)
        .await;

    let sims = client
        .sim_cards()
        .list(ListSimCardsParams {
            filter_status: Some(vec![SimCardStatusValue::Enabled]),
            ..Default::default()
        })
        .await
        .unwrap();
    let sim = &sims.data[0];
    assert_eq!(
        sim.status.as_ref().unwrap().value,
        Some(SimCardStatusValue::Enabled)
    );
    assert_eq!(
        sim.data_limit.as_ref().unwrap().amount.as_deref(),
        Some("2048")
    );

    let action = client.sim_cards().enable("sim_1").await.unwrap();
    assert_eq!(action["action_type"], json!("enable"));
}

#[tokio::test]
async fn sim_card_group_create() {
    let (server, client) = common::start().await;
    Mock::given(method("POST"))
        .and(path("/sim_card_groups"))
        .and(body_json(
            json!({"name": "fleet-a", "data_limit": {"amount": "10240", "unit": "MB"}}),
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {"record_type": "sim_card_group", "id": "grp_1", "name": "fleet-a",
                     "default": false, "data_limit": {"amount": "10240", "unit": "MB"}}
        })))
        .expect(1)
        .mount(&server)
        .await;

    let group = client
        .sim_card_groups()
        .create(SimCardGroupParams {
            data_limit: Some(telnyx::wireless::DataAmount {
                amount: Some("10240".into()),
                unit: Some("MB".into()),
            }),
            ..SimCardGroupParams::new("fleet-a")
        })
        .await
        .unwrap();
    assert_eq!(group.id.as_deref(), Some("grp_1"));
}

#[tokio::test]
async fn ai_chat_completion_is_openai_shaped() {
    let (server, client) = common::start().await;
    Mock::given(method("POST"))
        .and(path("/ai/chat/completions"))
        .and(body_json(json!({
            "model": "meta-llama/Meta-Llama-3.1-8B-Instruct",
            "messages": [
                {"role": "system", "content": "Be terse."},
                {"role": "user", "content": "Say hi in five words."}
            ],
            "max_tokens": 32
        })))
        // OpenAI-compatible: NOT data-enveloped.
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "id": "chat-1",
            "model": "meta-llama/Meta-Llama-3.1-8B-Instruct",
            "created": 1789000000,
            "choices": [{"index": 0, "finish_reason": "stop",
                          "message": {"role": "assistant", "content": "Hello there, nice meeting you"}}],
            "usage": {"prompt_tokens": 20, "completion_tokens": 7, "total_tokens": 27}
        })))
        .expect(1)
        .mount(&server)
        .await;

    let completion = client
        .ai()
        .chat_completion(ChatCompletionParams {
            max_tokens: Some(32),
            ..ChatCompletionParams::new(
                "meta-llama/Meta-Llama-3.1-8B-Instruct",
                [
                    ChatMessage::system("Be terse."),
                    ChatMessage::user("Say hi in five words."),
                ],
            )
        })
        .await
        .unwrap();
    assert_eq!(
        completion.first_content().as_deref(),
        Some("Hello there, nice meeting you")
    );
    assert_eq!(completion.usage.unwrap().total_tokens, Some(27));
}

#[tokio::test]
async fn ai_models_catalog() {
    let (server, client) = common::start().await;
    Mock::given(method("GET"))
        .and(path("/ai/models"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "object": "list",
            "data": [{"id": "meta-llama/Meta-Llama-3.1-8B-Instruct", "owned_by": "telnyx"}]
        })))
        .expect(1)
        .mount(&server)
        .await;

    let models = client.ai().models().await.unwrap();
    assert_eq!(models.data.len(), 1);
    let _: Value = json!(null);
}

/// Regression: production `/ai/models` sends `created` as a *naive* ISO 8601
/// string (caught by live smoke; older shapes used a unix integer — both must
/// parse). Body mirrors a real catalog entry.
#[tokio::test]
async fn ai_models_parse_production_shape() {
    let (server, client) = common::start().await;
    Mock::given(method("GET"))
        .and(path("/ai/models"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "object": "list",
            "data": [{
                "id": "google/gemma-2b-it",
                "object": "model",
                "created": "2026-07-12T03:57:41.261093",
                "base_model": null,
                "owned_by": "Telnyx",
                "organization": "google",
                "task": "text-generation",
                "context_length": 8192,
                "max_completion_tokens": null,
                "languages": ["en"],
                "parameters": 2506172416i64,
                "parameters_str": "2.5B",
                "tier": "small",
                "license": "gemma",
                "is_fine_tunable": false,
                "recommended_for_assistants": false
            }, {
                "id": "legacy/int-created",
                "created": 1789000000
            }]
        })))
        .expect(1)
        .mount(&server)
        .await;

    let models = client.ai().models().await.unwrap();
    let gemma = &models.data[0];
    assert_eq!(gemma.created.as_deref(), Some("2026-07-12T03:57:41.261093"));
    assert_eq!(gemma.context_length, Some(8192));
    assert_eq!(gemma.parameters_str.as_deref(), Some("2.5B"));
    assert_eq!(gemma.is_fine_tunable, Some(false));
    assert_eq!(models.data[1].created.as_deref(), Some("1789000000"));
}
