//! Machine-generated coverage for every Telnyx operation outside the curated
//! modules — 976 operations from spec commit `cecd2aa44e14`.
//!
//! Same transport, auth, retries, and error handling as the rest of the SDK,
//! with generated-tier conventions: every field is `Option`, unions are
//! `serde_json::Value`, string enums are open enums, and timestamps stay raw
//! `String`s (Telnyx mixes RFC 3339 and naive datetimes across surfaces).
//!
//! Entry point: [`Client::generated`](crate::Client::generated). Regenerate
//! with `cargo xtask generate`; do not edit by hand.

pub mod addresses;
pub mod advanced_number_orders;
pub mod anthropic_messages;
pub mod assistants;
pub mod audio;
pub mod audit_logs;
pub mod authentication_providers;
pub mod auto_recharge_preferences;
pub mod billing;
pub mod billing_groups;
pub mod brands;
pub mod bucket_ssl_certificate;
pub mod bucket_usage;
pub mod bulk_phone_number_campaigns;
pub mod bulk_phone_number_operations;
pub mod bundles;
pub mod call_commands;
pub mod call_information;
pub mod call_recordings;
pub mod campaign;
pub mod cdr_reports;
pub mod cdr_usage_reports;
pub mod chat;
pub mod clusters;
pub mod comments;
pub mod conference_commands;
pub mod connections;
pub mod conversation_histories;
pub mod conversations;
pub mod country_coverage;
pub mod coverage;
pub mod credential_connections;
pub mod credentials;
pub mod csv_downloads;
pub mod customer_service_record;
pub mod data_migration;
pub mod debugging;
pub mod dialogflow_integration;
pub mod dir_references;
pub mod display_identity_records;
pub mod documents;
pub mod dynamic_emergency_addresses;
pub mod dynamic_emergency_endpoints;
pub mod email_domain_dns_records;
pub mod email_domains;
pub mod email_events;
pub mod email_messages;
pub mod email_suppression_imports;
pub mod email_suppressions;
pub mod email_templates;
pub mod email_unsubscribe_groups;
pub mod email_validations;
pub mod email_verification;
pub mod email_webhooks;
pub mod embeddings;
pub mod enterprises;
pub mod enum_;
pub mod external_connections;
pub mod fine_tuning;
pub mod fqd_ns;
pub mod fqdn_connections;
pub mod global_i_ps;
pub mod hosted_numbers;
pub mod i_ps;
pub mod inexplicit_number_orders;
pub mod infringement_claims;
pub mod integration_secrets;
pub mod integrations;
pub mod inventory_level;
pub mod ip_addresses;
pub mod ip_connections;
pub mod ip_ranges;
pub mod kv_keys;
pub mod kv_namespaces;
pub mod managed_accounts;
pub mod mcp_servers;
pub mod mdr_detail_reports;
pub mod mdr_detailed_reports;
pub mod mdr_usage_reports;
pub mod messages;
pub mod messaging;
pub mod messaging_url_domains;
pub mod missions;
pub mod mobile_network_operators;
pub mod mobile_number_settings;
pub mod mobile_phone_numbers;
pub mod mobile_voice_connections;
pub mod networks;
pub mod notifications;
pub mod number_portout;
pub mod number_settings;
pub mod numbers_features;
pub mod o_auth_clients;
pub mod o_auth_discovery;
pub mod o_auth_grants;
pub mod o_auth_protocol;
pub mod open_ai_chat;
pub mod open_ai_embeddings;
pub mod opt_out_management;
pub mod organization_users;
pub mod ota_updates;
pub mod phone_number_batches;
pub mod phone_number_block_orders;
pub mod phone_number_blocks_background_jobs;
pub mod phone_number_campaigns;
pub mod phone_number_configurations;
pub mod phone_number_orders;
pub mod phone_number_porting;
pub mod phone_number_search;
pub mod phone_numbers;
pub mod porting_orders;
pub mod presigned_object_ur_ls;
pub mod private_wireless_gateways;
pub mod profiles;
pub mod programmable_fax_applications;
pub mod pronunciation_dictionaries;
pub mod public_internet_gateways;
pub mod push_credentials;
pub mod queue_commands;
pub mod rcs;
pub mod reference_data;
pub mod regions;
pub mod regulatory_requirements;
pub mod reporting;
pub mod reports;
pub mod reputation;
pub mod requirement_groups;
pub mod requirement_types;
pub mod requirements;
pub mod room_compositions;
pub mod room_participants;
pub mod room_recordings;
pub mod room_sessions;
pub mod rooms;
pub mod rooms_client_tokens;
pub mod session_analysis;
pub mod seti_observability;
pub mod shared_campaigns;
pub mod short_codes;
pub mod sim_card_actions;
pub mod sim_card_group_actions;
pub mod sim_card_groups;
pub mod sim_card_orders;
pub mod sim_cards;
pub mod siprec_connectors;
pub mod speech_to_text_batch_reports;
pub mod speech_to_text_capabilities;
pub mod speech_to_text_over_web_sockets;
pub mod speech_to_text_usage_reports;
pub mod stored_payment_transactions;
pub mod te_xml_rest_commands;
pub mod telco_data_usage_reports;
pub mod terms_of_service;
pub mod text_to_speech_commands;
pub mod traffic_policy_profiles;
pub mod uac_connections;
pub mod uncategorized;
pub mod usage_reports_beta;
pub mod user_addresses;
pub mod user_bundles;
pub mod user_tags;
pub mod verification_requests;
pub mod verified_numbers;
pub mod verify;
pub mod virtual_cross_connects;
pub mod voice_channels;
pub mod voice_clones;
pub mod voice_designs;
pub mod voice_sdk_stats;
pub mod wdr_detail_reports;
pub mod webhooks;
pub mod whatsapp_business_accounts;
pub mod whatsapp_message_templates;
pub mod whatsapp_messaging;
pub mod whatsapp_phone_numbers;
pub mod wire_guard_interfaces;
pub mod wireless_blocklists;
pub mod wireless_regions;
pub mod x402_payment_transactions;

/// Access point for the generated tier — one method per API area.
/// Obtained from [`Client::generated`](crate::Client::generated).
#[derive(Clone, Copy, Debug)]
pub struct Generated<'a> {
    pub(crate) client: &'a crate::Client,
}

impl<'a> Generated<'a> {
    /// Operations tagged `Addresses`.
    pub fn addresses(&self) -> addresses::AddressesApi<'a> {
        addresses::AddressesApi {
            client: self.client,
        }
    }

    /// Operations tagged `Advanced Number Orders`.
    pub fn advanced_number_orders(&self) -> advanced_number_orders::AdvancedNumberOrdersApi<'a> {
        advanced_number_orders::AdvancedNumberOrdersApi {
            client: self.client,
        }
    }

    /// Operations tagged `Anthropic Messages`.
    pub fn anthropic_messages(&self) -> anthropic_messages::AnthropicMessagesApi<'a> {
        anthropic_messages::AnthropicMessagesApi {
            client: self.client,
        }
    }

    /// Operations tagged `Assistants`.
    pub fn assistants(&self) -> assistants::AssistantsApi<'a> {
        assistants::AssistantsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Audio`.
    pub fn audio(&self) -> audio::AudioApi<'a> {
        audio::AudioApi {
            client: self.client,
        }
    }

    /// Operations tagged `Audit Logs`.
    pub fn audit_logs(&self) -> audit_logs::AuditLogsApi<'a> {
        audit_logs::AuditLogsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Authentication Providers`.
    pub fn authentication_providers(
        &self,
    ) -> authentication_providers::AuthenticationProvidersApi<'a> {
        authentication_providers::AuthenticationProvidersApi {
            client: self.client,
        }
    }

    /// Operations tagged `AutoRechargePreferences`.
    pub fn auto_recharge_preferences(
        &self,
    ) -> auto_recharge_preferences::AutoRechargePreferencesApi<'a> {
        auto_recharge_preferences::AutoRechargePreferencesApi {
            client: self.client,
        }
    }

    /// Operations tagged `Billing`.
    pub fn billing(&self) -> billing::BillingApi<'a> {
        billing::BillingApi {
            client: self.client,
        }
    }

    /// Operations tagged `Billing Groups`.
    pub fn billing_groups(&self) -> billing_groups::BillingGroupsApi<'a> {
        billing_groups::BillingGroupsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Brands`.
    pub fn brands(&self) -> brands::BrandsApi<'a> {
        brands::BrandsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Bucket SSL Certificate`.
    pub fn bucket_ssl_certificate(&self) -> bucket_ssl_certificate::BucketSslCertificateApi<'a> {
        bucket_ssl_certificate::BucketSslCertificateApi {
            client: self.client,
        }
    }

    /// Operations tagged `Bucket Usage`.
    pub fn bucket_usage(&self) -> bucket_usage::BucketUsageApi<'a> {
        bucket_usage::BucketUsageApi {
            client: self.client,
        }
    }

    /// Operations tagged `Bulk Phone Number Campaigns`.
    pub fn bulk_phone_number_campaigns(
        &self,
    ) -> bulk_phone_number_campaigns::BulkPhoneNumberCampaignsApi<'a> {
        bulk_phone_number_campaigns::BulkPhoneNumberCampaignsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Bulk Phone Number Operations`.
    pub fn bulk_phone_number_operations(
        &self,
    ) -> bulk_phone_number_operations::BulkPhoneNumberOperationsApi<'a> {
        bulk_phone_number_operations::BulkPhoneNumberOperationsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Bundles`.
    pub fn bundles(&self) -> bundles::BundlesApi<'a> {
        bundles::BundlesApi {
            client: self.client,
        }
    }

    /// Operations tagged `Call Commands`.
    pub fn call_commands(&self) -> call_commands::CallCommandsApi<'a> {
        call_commands::CallCommandsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Call Information`.
    pub fn call_information(&self) -> call_information::CallInformationApi<'a> {
        call_information::CallInformationApi {
            client: self.client,
        }
    }

    /// Operations tagged `Call Recordings`.
    pub fn call_recordings(&self) -> call_recordings::CallRecordingsApi<'a> {
        call_recordings::CallRecordingsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Campaign`.
    pub fn campaign(&self) -> campaign::CampaignApi<'a> {
        campaign::CampaignApi {
            client: self.client,
        }
    }

    /// Operations tagged `CDR Reports`.
    pub fn cdr_reports(&self) -> cdr_reports::CdrReportsApi<'a> {
        cdr_reports::CdrReportsApi {
            client: self.client,
        }
    }

    /// Operations tagged `CDR Usage Reports`.
    pub fn cdr_usage_reports(&self) -> cdr_usage_reports::CdrUsageReportsApi<'a> {
        cdr_usage_reports::CdrUsageReportsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Chat`.
    pub fn chat(&self) -> chat::ChatApi<'a> {
        chat::ChatApi {
            client: self.client,
        }
    }

    /// Operations tagged `Clusters`.
    pub fn clusters(&self) -> clusters::ClustersApi<'a> {
        clusters::ClustersApi {
            client: self.client,
        }
    }

    /// Operations tagged `Comments`.
    pub fn comments(&self) -> comments::CommentsApi<'a> {
        comments::CommentsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Conference Commands`.
    pub fn conference_commands(&self) -> conference_commands::ConferenceCommandsApi<'a> {
        conference_commands::ConferenceCommandsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Connections`.
    pub fn connections(&self) -> connections::ConnectionsApi<'a> {
        connections::ConnectionsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Conversation Histories`.
    pub fn conversation_histories(&self) -> conversation_histories::ConversationHistoriesApi<'a> {
        conversation_histories::ConversationHistoriesApi {
            client: self.client,
        }
    }

    /// Operations tagged `Conversations`.
    pub fn conversations(&self) -> conversations::ConversationsApi<'a> {
        conversations::ConversationsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Country Coverage`.
    pub fn country_coverage(&self) -> country_coverage::CountryCoverageApi<'a> {
        country_coverage::CountryCoverageApi {
            client: self.client,
        }
    }

    /// Operations tagged `Coverage`.
    pub fn coverage(&self) -> coverage::CoverageApi<'a> {
        coverage::CoverageApi {
            client: self.client,
        }
    }

    /// Operations tagged `Credential Connections`.
    pub fn credential_connections(&self) -> credential_connections::CredentialConnectionsApi<'a> {
        credential_connections::CredentialConnectionsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Credentials`.
    pub fn credentials(&self) -> credentials::CredentialsApi<'a> {
        credentials::CredentialsApi {
            client: self.client,
        }
    }

    /// Operations tagged `CSV Downloads`.
    pub fn csv_downloads(&self) -> csv_downloads::CsvDownloadsApi<'a> {
        csv_downloads::CsvDownloadsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Customer Service Record`.
    pub fn customer_service_record(&self) -> customer_service_record::CustomerServiceRecordApi<'a> {
        customer_service_record::CustomerServiceRecordApi {
            client: self.client,
        }
    }

    /// Operations tagged `Data Migration`.
    pub fn data_migration(&self) -> data_migration::DataMigrationApi<'a> {
        data_migration::DataMigrationApi {
            client: self.client,
        }
    }

    /// Operations tagged `Debugging`.
    pub fn debugging(&self) -> debugging::DebuggingApi<'a> {
        debugging::DebuggingApi {
            client: self.client,
        }
    }

    /// Operations tagged `Dialogflow Integration`.
    pub fn dialogflow_integration(&self) -> dialogflow_integration::DialogflowIntegrationApi<'a> {
        dialogflow_integration::DialogflowIntegrationApi {
            client: self.client,
        }
    }

    /// Operations tagged `DIR References`.
    pub fn dir_references(&self) -> dir_references::DirReferencesApi<'a> {
        dir_references::DirReferencesApi {
            client: self.client,
        }
    }

    /// Operations tagged `Display Identity Records`.
    pub fn display_identity_records(
        &self,
    ) -> display_identity_records::DisplayIdentityRecordsApi<'a> {
        display_identity_records::DisplayIdentityRecordsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Documents`.
    pub fn documents(&self) -> documents::DocumentsApi<'a> {
        documents::DocumentsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Dynamic Emergency Addresses`.
    pub fn dynamic_emergency_addresses(
        &self,
    ) -> dynamic_emergency_addresses::DynamicEmergencyAddressesApi<'a> {
        dynamic_emergency_addresses::DynamicEmergencyAddressesApi {
            client: self.client,
        }
    }

    /// Operations tagged `Dynamic Emergency Endpoints`.
    pub fn dynamic_emergency_endpoints(
        &self,
    ) -> dynamic_emergency_endpoints::DynamicEmergencyEndpointsApi<'a> {
        dynamic_emergency_endpoints::DynamicEmergencyEndpointsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Email Domain DNS Records`.
    pub fn email_domain_dns_records(
        &self,
    ) -> email_domain_dns_records::EmailDomainDnsRecordsApi<'a> {
        email_domain_dns_records::EmailDomainDnsRecordsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Email Domains`.
    pub fn email_domains(&self) -> email_domains::EmailDomainsApi<'a> {
        email_domains::EmailDomainsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Email Events`.
    pub fn email_events(&self) -> email_events::EmailEventsApi<'a> {
        email_events::EmailEventsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Email Messages`.
    pub fn email_messages(&self) -> email_messages::EmailMessagesApi<'a> {
        email_messages::EmailMessagesApi {
            client: self.client,
        }
    }

    /// Operations tagged `Email Suppression Imports`.
    pub fn email_suppression_imports(
        &self,
    ) -> email_suppression_imports::EmailSuppressionImportsApi<'a> {
        email_suppression_imports::EmailSuppressionImportsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Email Suppressions`.
    pub fn email_suppressions(&self) -> email_suppressions::EmailSuppressionsApi<'a> {
        email_suppressions::EmailSuppressionsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Email Templates`.
    pub fn email_templates(&self) -> email_templates::EmailTemplatesApi<'a> {
        email_templates::EmailTemplatesApi {
            client: self.client,
        }
    }

    /// Operations tagged `Email Unsubscribe Groups`.
    pub fn email_unsubscribe_groups(
        &self,
    ) -> email_unsubscribe_groups::EmailUnsubscribeGroupsApi<'a> {
        email_unsubscribe_groups::EmailUnsubscribeGroupsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Email Validations`.
    pub fn email_validations(&self) -> email_validations::EmailValidationsApi<'a> {
        email_validations::EmailValidationsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Email Verification`.
    pub fn email_verification(&self) -> email_verification::EmailVerificationApi<'a> {
        email_verification::EmailVerificationApi {
            client: self.client,
        }
    }

    /// Operations tagged `Email Webhooks`.
    pub fn email_webhooks(&self) -> email_webhooks::EmailWebhooksApi<'a> {
        email_webhooks::EmailWebhooksApi {
            client: self.client,
        }
    }

    /// Operations tagged `Embeddings`.
    pub fn embeddings(&self) -> embeddings::EmbeddingsApi<'a> {
        embeddings::EmbeddingsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Enterprises`.
    pub fn enterprises(&self) -> enterprises::EnterprisesApi<'a> {
        enterprises::EnterprisesApi {
            client: self.client,
        }
    }

    /// Operations tagged `Enum`.
    pub fn enum_(&self) -> enum_::EnumApi<'a> {
        enum_::EnumApi {
            client: self.client,
        }
    }

    /// Operations tagged `External Connections`.
    pub fn external_connections(&self) -> external_connections::ExternalConnectionsApi<'a> {
        external_connections::ExternalConnectionsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Fine Tuning`.
    pub fn fine_tuning(&self) -> fine_tuning::FineTuningApi<'a> {
        fine_tuning::FineTuningApi {
            client: self.client,
        }
    }

    /// Operations tagged `FQDNs`.
    pub fn fqd_ns(&self) -> fqd_ns::FqdNsApi<'a> {
        fqd_ns::FqdNsApi {
            client: self.client,
        }
    }

    /// Operations tagged `FQDN Connections`.
    pub fn fqdn_connections(&self) -> fqdn_connections::FqdnConnectionsApi<'a> {
        fqdn_connections::FqdnConnectionsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Global IPs`.
    pub fn global_i_ps(&self) -> global_i_ps::GlobalIPsApi<'a> {
        global_i_ps::GlobalIPsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Hosted Numbers`.
    pub fn hosted_numbers(&self) -> hosted_numbers::HostedNumbersApi<'a> {
        hosted_numbers::HostedNumbersApi {
            client: self.client,
        }
    }

    /// Operations tagged `IPs`.
    pub fn i_ps(&self) -> i_ps::IPsApi<'a> {
        i_ps::IPsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Inexplicit Number Orders`.
    pub fn inexplicit_number_orders(
        &self,
    ) -> inexplicit_number_orders::InexplicitNumberOrdersApi<'a> {
        inexplicit_number_orders::InexplicitNumberOrdersApi {
            client: self.client,
        }
    }

    /// Operations tagged `Infringement Claims`.
    pub fn infringement_claims(&self) -> infringement_claims::InfringementClaimsApi<'a> {
        infringement_claims::InfringementClaimsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Integration Secrets`.
    pub fn integration_secrets(&self) -> integration_secrets::IntegrationSecretsApi<'a> {
        integration_secrets::IntegrationSecretsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Integrations`.
    pub fn integrations(&self) -> integrations::IntegrationsApi<'a> {
        integrations::IntegrationsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Inventory Level`.
    pub fn inventory_level(&self) -> inventory_level::InventoryLevelApi<'a> {
        inventory_level::InventoryLevelApi {
            client: self.client,
        }
    }

    /// Operations tagged `IP Addresses`.
    pub fn ip_addresses(&self) -> ip_addresses::IpAddressesApi<'a> {
        ip_addresses::IpAddressesApi {
            client: self.client,
        }
    }

    /// Operations tagged `IP Connections`.
    pub fn ip_connections(&self) -> ip_connections::IpConnectionsApi<'a> {
        ip_connections::IpConnectionsApi {
            client: self.client,
        }
    }

    /// Operations tagged `IP Ranges`.
    pub fn ip_ranges(&self) -> ip_ranges::IpRangesApi<'a> {
        ip_ranges::IpRangesApi {
            client: self.client,
        }
    }

    /// Operations tagged `kv keys`.
    pub fn kv_keys(&self) -> kv_keys::KvKeysApi<'a> {
        kv_keys::KvKeysApi {
            client: self.client,
        }
    }

    /// Operations tagged `kv namespaces`.
    pub fn kv_namespaces(&self) -> kv_namespaces::KvNamespacesApi<'a> {
        kv_namespaces::KvNamespacesApi {
            client: self.client,
        }
    }

    /// Operations tagged `Managed Accounts`.
    pub fn managed_accounts(&self) -> managed_accounts::ManagedAccountsApi<'a> {
        managed_accounts::ManagedAccountsApi {
            client: self.client,
        }
    }

    /// Operations tagged `MCP Servers`.
    pub fn mcp_servers(&self) -> mcp_servers::McpServersApi<'a> {
        mcp_servers::McpServersApi {
            client: self.client,
        }
    }

    /// Operations tagged `MDR Detail Reports`.
    pub fn mdr_detail_reports(&self) -> mdr_detail_reports::MdrDetailReportsApi<'a> {
        mdr_detail_reports::MdrDetailReportsApi {
            client: self.client,
        }
    }

    /// Operations tagged `MDR Detailed Reports`.
    pub fn mdr_detailed_reports(&self) -> mdr_detailed_reports::MdrDetailedReportsApi<'a> {
        mdr_detailed_reports::MdrDetailedReportsApi {
            client: self.client,
        }
    }

    /// Operations tagged `MDR Usage Reports`.
    pub fn mdr_usage_reports(&self) -> mdr_usage_reports::MdrUsageReportsApi<'a> {
        mdr_usage_reports::MdrUsageReportsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Messages`.
    pub fn messages(&self) -> messages::MessagesApi<'a> {
        messages::MessagesApi {
            client: self.client,
        }
    }

    /// Operations tagged `Messaging`.
    pub fn messaging(&self) -> messaging::MessagingApi<'a> {
        messaging::MessagingApi {
            client: self.client,
        }
    }

    /// Operations tagged `Messaging URL Domains`.
    pub fn messaging_url_domains(&self) -> messaging_url_domains::MessagingUrlDomainsApi<'a> {
        messaging_url_domains::MessagingUrlDomainsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Missions`.
    pub fn missions(&self) -> missions::MissionsApi<'a> {
        missions::MissionsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Mobile Network Operators`.
    pub fn mobile_network_operators(
        &self,
    ) -> mobile_network_operators::MobileNetworkOperatorsApi<'a> {
        mobile_network_operators::MobileNetworkOperatorsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Mobile Number Settings`.
    pub fn mobile_number_settings(&self) -> mobile_number_settings::MobileNumberSettingsApi<'a> {
        mobile_number_settings::MobileNumberSettingsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Mobile Phone Numbers`.
    pub fn mobile_phone_numbers(&self) -> mobile_phone_numbers::MobilePhoneNumbersApi<'a> {
        mobile_phone_numbers::MobilePhoneNumbersApi {
            client: self.client,
        }
    }

    /// Operations tagged `Mobile Voice Connections`.
    pub fn mobile_voice_connections(
        &self,
    ) -> mobile_voice_connections::MobileVoiceConnectionsApi<'a> {
        mobile_voice_connections::MobileVoiceConnectionsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Networks`.
    pub fn networks(&self) -> networks::NetworksApi<'a> {
        networks::NetworksApi {
            client: self.client,
        }
    }

    /// Operations tagged `Notifications`.
    pub fn notifications(&self) -> notifications::NotificationsApi<'a> {
        notifications::NotificationsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Number Portout`.
    pub fn number_portout(&self) -> number_portout::NumberPortoutApi<'a> {
        number_portout::NumberPortoutApi {
            client: self.client,
        }
    }

    /// Operations tagged `Number Settings`.
    pub fn number_settings(&self) -> number_settings::NumberSettingsApi<'a> {
        number_settings::NumberSettingsApi {
            client: self.client,
        }
    }

    /// Operations tagged `numbers features`.
    pub fn numbers_features(&self) -> numbers_features::NumbersFeaturesApi<'a> {
        numbers_features::NumbersFeaturesApi {
            client: self.client,
        }
    }

    /// Operations tagged `OAuth Clients`.
    pub fn o_auth_clients(&self) -> o_auth_clients::OAuthClientsApi<'a> {
        o_auth_clients::OAuthClientsApi {
            client: self.client,
        }
    }

    /// Operations tagged `OAuth Discovery`.
    pub fn o_auth_discovery(&self) -> o_auth_discovery::OAuthDiscoveryApi<'a> {
        o_auth_discovery::OAuthDiscoveryApi {
            client: self.client,
        }
    }

    /// Operations tagged `OAuth Grants`.
    pub fn o_auth_grants(&self) -> o_auth_grants::OAuthGrantsApi<'a> {
        o_auth_grants::OAuthGrantsApi {
            client: self.client,
        }
    }

    /// Operations tagged `OAuth Protocol`.
    pub fn o_auth_protocol(&self) -> o_auth_protocol::OAuthProtocolApi<'a> {
        o_auth_protocol::OAuthProtocolApi {
            client: self.client,
        }
    }

    /// Operations tagged `OpenAI Chat`.
    pub fn open_ai_chat(&self) -> open_ai_chat::OpenAiChatApi<'a> {
        open_ai_chat::OpenAiChatApi {
            client: self.client,
        }
    }

    /// Operations tagged `OpenAI Embeddings`.
    pub fn open_ai_embeddings(&self) -> open_ai_embeddings::OpenAiEmbeddingsApi<'a> {
        open_ai_embeddings::OpenAiEmbeddingsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Opt-Out Management`.
    pub fn opt_out_management(&self) -> opt_out_management::OptOutManagementApi<'a> {
        opt_out_management::OptOutManagementApi {
            client: self.client,
        }
    }

    /// Operations tagged `Organization Users`.
    pub fn organization_users(&self) -> organization_users::OrganizationUsersApi<'a> {
        organization_users::OrganizationUsersApi {
            client: self.client,
        }
    }

    /// Operations tagged `OTA updates`.
    pub fn ota_updates(&self) -> ota_updates::OtaUpdatesApi<'a> {
        ota_updates::OtaUpdatesApi {
            client: self.client,
        }
    }

    /// Operations tagged `Phone Number Batches`.
    pub fn phone_number_batches(&self) -> phone_number_batches::PhoneNumberBatchesApi<'a> {
        phone_number_batches::PhoneNumberBatchesApi {
            client: self.client,
        }
    }

    /// Operations tagged `Phone Number Block Orders`.
    pub fn phone_number_block_orders(
        &self,
    ) -> phone_number_block_orders::PhoneNumberBlockOrdersApi<'a> {
        phone_number_block_orders::PhoneNumberBlockOrdersApi {
            client: self.client,
        }
    }

    /// Operations tagged `Phone Number Blocks Background Jobs`.
    pub fn phone_number_blocks_background_jobs(
        &self,
    ) -> phone_number_blocks_background_jobs::PhoneNumberBlocksBackgroundJobsApi<'a> {
        phone_number_blocks_background_jobs::PhoneNumberBlocksBackgroundJobsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Phone Number Campaigns`.
    pub fn phone_number_campaigns(&self) -> phone_number_campaigns::PhoneNumberCampaignsApi<'a> {
        phone_number_campaigns::PhoneNumberCampaignsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Phone Number Configurations`.
    pub fn phone_number_configurations(
        &self,
    ) -> phone_number_configurations::PhoneNumberConfigurationsApi<'a> {
        phone_number_configurations::PhoneNumberConfigurationsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Phone Number Orders`.
    pub fn phone_number_orders(&self) -> phone_number_orders::PhoneNumberOrdersApi<'a> {
        phone_number_orders::PhoneNumberOrdersApi {
            client: self.client,
        }
    }

    /// Operations tagged `Phone Number Porting`.
    pub fn phone_number_porting(&self) -> phone_number_porting::PhoneNumberPortingApi<'a> {
        phone_number_porting::PhoneNumberPortingApi {
            client: self.client,
        }
    }

    /// Operations tagged `Phone Number Search`.
    pub fn phone_number_search(&self) -> phone_number_search::PhoneNumberSearchApi<'a> {
        phone_number_search::PhoneNumberSearchApi {
            client: self.client,
        }
    }

    /// Operations tagged `Phone Numbers`.
    pub fn phone_numbers(&self) -> phone_numbers::PhoneNumbersApi<'a> {
        phone_numbers::PhoneNumbersApi {
            client: self.client,
        }
    }

    /// Operations tagged `Porting Orders`.
    pub fn porting_orders(&self) -> porting_orders::PortingOrdersApi<'a> {
        porting_orders::PortingOrdersApi {
            client: self.client,
        }
    }

    /// Operations tagged `Presigned Object URLs`.
    pub fn presigned_object_ur_ls(&self) -> presigned_object_ur_ls::PresignedObjectUrLsApi<'a> {
        presigned_object_ur_ls::PresignedObjectUrLsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Private Wireless Gateways`.
    pub fn private_wireless_gateways(
        &self,
    ) -> private_wireless_gateways::PrivateWirelessGatewaysApi<'a> {
        private_wireless_gateways::PrivateWirelessGatewaysApi {
            client: self.client,
        }
    }

    /// Operations tagged `Profiles`.
    pub fn profiles(&self) -> profiles::ProfilesApi<'a> {
        profiles::ProfilesApi {
            client: self.client,
        }
    }

    /// Operations tagged `Programmable Fax Applications`.
    pub fn programmable_fax_applications(
        &self,
    ) -> programmable_fax_applications::ProgrammableFaxApplicationsApi<'a> {
        programmable_fax_applications::ProgrammableFaxApplicationsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Pronunciation Dictionaries`.
    pub fn pronunciation_dictionaries(
        &self,
    ) -> pronunciation_dictionaries::PronunciationDictionariesApi<'a> {
        pronunciation_dictionaries::PronunciationDictionariesApi {
            client: self.client,
        }
    }

    /// Operations tagged `Public Internet Gateways`.
    pub fn public_internet_gateways(
        &self,
    ) -> public_internet_gateways::PublicInternetGatewaysApi<'a> {
        public_internet_gateways::PublicInternetGatewaysApi {
            client: self.client,
        }
    }

    /// Operations tagged `Push Credentials`.
    pub fn push_credentials(&self) -> push_credentials::PushCredentialsApi<'a> {
        push_credentials::PushCredentialsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Queue Commands`.
    pub fn queue_commands(&self) -> queue_commands::QueueCommandsApi<'a> {
        queue_commands::QueueCommandsApi {
            client: self.client,
        }
    }

    /// Operations tagged `RCS`.
    pub fn rcs(&self) -> rcs::RcsApi<'a> {
        rcs::RcsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Reference Data`.
    pub fn reference_data(&self) -> reference_data::ReferenceDataApi<'a> {
        reference_data::ReferenceDataApi {
            client: self.client,
        }
    }

    /// Operations tagged `Regions`.
    pub fn regions(&self) -> regions::RegionsApi<'a> {
        regions::RegionsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Regulatory Requirements`.
    pub fn regulatory_requirements(
        &self,
    ) -> regulatory_requirements::RegulatoryRequirementsApi<'a> {
        regulatory_requirements::RegulatoryRequirementsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Reporting`.
    pub fn reporting(&self) -> reporting::ReportingApi<'a> {
        reporting::ReportingApi {
            client: self.client,
        }
    }

    /// Operations tagged `Reports`.
    pub fn reports(&self) -> reports::ReportsApi<'a> {
        reports::ReportsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Reputation`.
    pub fn reputation(&self) -> reputation::ReputationApi<'a> {
        reputation::ReputationApi {
            client: self.client,
        }
    }

    /// Operations tagged `Requirement Groups`.
    pub fn requirement_groups(&self) -> requirement_groups::RequirementGroupsApi<'a> {
        requirement_groups::RequirementGroupsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Requirement Types`.
    pub fn requirement_types(&self) -> requirement_types::RequirementTypesApi<'a> {
        requirement_types::RequirementTypesApi {
            client: self.client,
        }
    }

    /// Operations tagged `Requirements`.
    pub fn requirements(&self) -> requirements::RequirementsApi<'a> {
        requirements::RequirementsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Room Compositions`.
    pub fn room_compositions(&self) -> room_compositions::RoomCompositionsApi<'a> {
        room_compositions::RoomCompositionsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Room Participants`.
    pub fn room_participants(&self) -> room_participants::RoomParticipantsApi<'a> {
        room_participants::RoomParticipantsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Room Recordings`.
    pub fn room_recordings(&self) -> room_recordings::RoomRecordingsApi<'a> {
        room_recordings::RoomRecordingsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Room Sessions`.
    pub fn room_sessions(&self) -> room_sessions::RoomSessionsApi<'a> {
        room_sessions::RoomSessionsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Rooms`.
    pub fn rooms(&self) -> rooms::RoomsApi<'a> {
        rooms::RoomsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Rooms Client Tokens`.
    pub fn rooms_client_tokens(&self) -> rooms_client_tokens::RoomsClientTokensApi<'a> {
        rooms_client_tokens::RoomsClientTokensApi {
            client: self.client,
        }
    }

    /// Operations tagged `Session Analysis`.
    pub fn session_analysis(&self) -> session_analysis::SessionAnalysisApi<'a> {
        session_analysis::SessionAnalysisApi {
            client: self.client,
        }
    }

    /// Operations tagged `SETI Observability`.
    pub fn seti_observability(&self) -> seti_observability::SetiObservabilityApi<'a> {
        seti_observability::SetiObservabilityApi {
            client: self.client,
        }
    }

    /// Operations tagged `Shared Campaigns`.
    pub fn shared_campaigns(&self) -> shared_campaigns::SharedCampaignsApi<'a> {
        shared_campaigns::SharedCampaignsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Short Codes`.
    pub fn short_codes(&self) -> short_codes::ShortCodesApi<'a> {
        short_codes::ShortCodesApi {
            client: self.client,
        }
    }

    /// Operations tagged `SIM Card Actions`.
    pub fn sim_card_actions(&self) -> sim_card_actions::SimCardActionsApi<'a> {
        sim_card_actions::SimCardActionsApi {
            client: self.client,
        }
    }

    /// Operations tagged `SIM Card Group Actions`.
    pub fn sim_card_group_actions(&self) -> sim_card_group_actions::SimCardGroupActionsApi<'a> {
        sim_card_group_actions::SimCardGroupActionsApi {
            client: self.client,
        }
    }

    /// Operations tagged `SIM Card Groups`.
    pub fn sim_card_groups(&self) -> sim_card_groups::SimCardGroupsApi<'a> {
        sim_card_groups::SimCardGroupsApi {
            client: self.client,
        }
    }

    /// Operations tagged `SIM Card Orders`.
    pub fn sim_card_orders(&self) -> sim_card_orders::SimCardOrdersApi<'a> {
        sim_card_orders::SimCardOrdersApi {
            client: self.client,
        }
    }

    /// Operations tagged `SIM Cards`.
    pub fn sim_cards(&self) -> sim_cards::SimCardsApi<'a> {
        sim_cards::SimCardsApi {
            client: self.client,
        }
    }

    /// Operations tagged `SIPREC Connectors`.
    pub fn siprec_connectors(&self) -> siprec_connectors::SiprecConnectorsApi<'a> {
        siprec_connectors::SiprecConnectorsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Speech to Text Batch Reports`.
    pub fn speech_to_text_batch_reports(
        &self,
    ) -> speech_to_text_batch_reports::SpeechToTextBatchReportsApi<'a> {
        speech_to_text_batch_reports::SpeechToTextBatchReportsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Speech To Text Capabilities`.
    pub fn speech_to_text_capabilities(
        &self,
    ) -> speech_to_text_capabilities::SpeechToTextCapabilitiesApi<'a> {
        speech_to_text_capabilities::SpeechToTextCapabilitiesApi {
            client: self.client,
        }
    }

    /// Operations tagged `Speech To Text over WebSockets`.
    pub fn speech_to_text_over_web_sockets(
        &self,
    ) -> speech_to_text_over_web_sockets::SpeechToTextOverWebSocketsApi<'a> {
        speech_to_text_over_web_sockets::SpeechToTextOverWebSocketsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Speech to text Usage Reports`.
    pub fn speech_to_text_usage_reports(
        &self,
    ) -> speech_to_text_usage_reports::SpeechToTextUsageReportsApi<'a> {
        speech_to_text_usage_reports::SpeechToTextUsageReportsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Stored Payment Transactions`.
    pub fn stored_payment_transactions(
        &self,
    ) -> stored_payment_transactions::StoredPaymentTransactionsApi<'a> {
        stored_payment_transactions::StoredPaymentTransactionsApi {
            client: self.client,
        }
    }

    /// Operations tagged `TeXML REST Commands`.
    pub fn te_xml_rest_commands(&self) -> te_xml_rest_commands::TeXmlRestCommandsApi<'a> {
        te_xml_rest_commands::TeXmlRestCommandsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Telco Data Usage Reports`.
    pub fn telco_data_usage_reports(
        &self,
    ) -> telco_data_usage_reports::TelcoDataUsageReportsApi<'a> {
        telco_data_usage_reports::TelcoDataUsageReportsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Terms of Service`.
    pub fn terms_of_service(&self) -> terms_of_service::TermsOfServiceApi<'a> {
        terms_of_service::TermsOfServiceApi {
            client: self.client,
        }
    }

    /// Operations tagged `Text To Speech Commands`.
    pub fn text_to_speech_commands(&self) -> text_to_speech_commands::TextToSpeechCommandsApi<'a> {
        text_to_speech_commands::TextToSpeechCommandsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Traffic Policy Profiles`.
    pub fn traffic_policy_profiles(&self) -> traffic_policy_profiles::TrafficPolicyProfilesApi<'a> {
        traffic_policy_profiles::TrafficPolicyProfilesApi {
            client: self.client,
        }
    }

    /// Operations tagged `UAC Connections`.
    pub fn uac_connections(&self) -> uac_connections::UacConnectionsApi<'a> {
        uac_connections::UacConnectionsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Uncategorized`.
    pub fn uncategorized(&self) -> uncategorized::UncategorizedApi<'a> {
        uncategorized::UncategorizedApi {
            client: self.client,
        }
    }

    /// Operations tagged `Usage Reports (BETA)`.
    pub fn usage_reports_beta(&self) -> usage_reports_beta::UsageReportsBetaApi<'a> {
        usage_reports_beta::UsageReportsBetaApi {
            client: self.client,
        }
    }

    /// Operations tagged `UserAddresses`.
    pub fn user_addresses(&self) -> user_addresses::UserAddressesApi<'a> {
        user_addresses::UserAddressesApi {
            client: self.client,
        }
    }

    /// Operations tagged `User Bundles`.
    pub fn user_bundles(&self) -> user_bundles::UserBundlesApi<'a> {
        user_bundles::UserBundlesApi {
            client: self.client,
        }
    }

    /// Operations tagged `User Tags`.
    pub fn user_tags(&self) -> user_tags::UserTagsApi<'a> {
        user_tags::UserTagsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Verification Requests`.
    pub fn verification_requests(&self) -> verification_requests::VerificationRequestsApi<'a> {
        verification_requests::VerificationRequestsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Verified Numbers`.
    pub fn verified_numbers(&self) -> verified_numbers::VerifiedNumbersApi<'a> {
        verified_numbers::VerifiedNumbersApi {
            client: self.client,
        }
    }

    /// Operations tagged `Verify`.
    pub fn verify(&self) -> verify::VerifyApi<'a> {
        verify::VerifyApi {
            client: self.client,
        }
    }

    /// Operations tagged `Virtual Cross Connects`.
    pub fn virtual_cross_connects(&self) -> virtual_cross_connects::VirtualCrossConnectsApi<'a> {
        virtual_cross_connects::VirtualCrossConnectsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Voice Channels`.
    pub fn voice_channels(&self) -> voice_channels::VoiceChannelsApi<'a> {
        voice_channels::VoiceChannelsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Voice Clones`.
    pub fn voice_clones(&self) -> voice_clones::VoiceClonesApi<'a> {
        voice_clones::VoiceClonesApi {
            client: self.client,
        }
    }

    /// Operations tagged `Voice Designs`.
    pub fn voice_designs(&self) -> voice_designs::VoiceDesignsApi<'a> {
        voice_designs::VoiceDesignsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Voice SDK Stats`.
    pub fn voice_sdk_stats(&self) -> voice_sdk_stats::VoiceSdkStatsApi<'a> {
        voice_sdk_stats::VoiceSdkStatsApi {
            client: self.client,
        }
    }

    /// Operations tagged `WDR Detail Reports`.
    pub fn wdr_detail_reports(&self) -> wdr_detail_reports::WdrDetailReportsApi<'a> {
        wdr_detail_reports::WdrDetailReportsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Webhooks`.
    pub fn webhooks(&self) -> webhooks::WebhooksApi<'a> {
        webhooks::WebhooksApi {
            client: self.client,
        }
    }

    /// Operations tagged `Whatsapp Business Accounts`.
    pub fn whatsapp_business_accounts(
        &self,
    ) -> whatsapp_business_accounts::WhatsappBusinessAccountsApi<'a> {
        whatsapp_business_accounts::WhatsappBusinessAccountsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Whatsapp Message Templates`.
    pub fn whatsapp_message_templates(
        &self,
    ) -> whatsapp_message_templates::WhatsappMessageTemplatesApi<'a> {
        whatsapp_message_templates::WhatsappMessageTemplatesApi {
            client: self.client,
        }
    }

    /// Operations tagged `Whatsapp messaging`.
    pub fn whatsapp_messaging(&self) -> whatsapp_messaging::WhatsappMessagingApi<'a> {
        whatsapp_messaging::WhatsappMessagingApi {
            client: self.client,
        }
    }

    /// Operations tagged `Whatsapp Phone Numbers`.
    pub fn whatsapp_phone_numbers(&self) -> whatsapp_phone_numbers::WhatsappPhoneNumbersApi<'a> {
        whatsapp_phone_numbers::WhatsappPhoneNumbersApi {
            client: self.client,
        }
    }

    /// Operations tagged `WireGuard Interfaces`.
    pub fn wire_guard_interfaces(&self) -> wire_guard_interfaces::WireGuardInterfacesApi<'a> {
        wire_guard_interfaces::WireGuardInterfacesApi {
            client: self.client,
        }
    }

    /// Operations tagged `Wireless Blocklists`.
    pub fn wireless_blocklists(&self) -> wireless_blocklists::WirelessBlocklistsApi<'a> {
        wireless_blocklists::WirelessBlocklistsApi {
            client: self.client,
        }
    }

    /// Operations tagged `Wireless Regions`.
    pub fn wireless_regions(&self) -> wireless_regions::WirelessRegionsApi<'a> {
        wireless_regions::WirelessRegionsApi {
            client: self.client,
        }
    }

    /// Operations tagged `x402 Payment Transactions`.
    pub fn x402_payment_transactions(
        &self,
    ) -> x402_payment_transactions::X402PaymentTransactionsApi<'a> {
        x402_payment_transactions::X402PaymentTransactionsApi {
            client: self.client,
        }
    }
}
