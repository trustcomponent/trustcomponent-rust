use std::sync::Arc;

use crate::apis::configuration::Configuration;
use crate::{apis, models};
use crate::Error;

/// The resources of Captcha.
pub struct CaptchaModule {
    pub verifications: CaptchaVerifications,
}

impl CaptchaModule {
    pub(crate) fn new(configuration: Arc<Configuration>) -> Self {
        Self {
            verifications: CaptchaVerifications { configuration: configuration.clone() },
        }
    }
}

pub struct CaptchaVerifications {
    configuration: Arc<Configuration>,
}

impl CaptchaVerifications {
    pub async fn get_result(&self, params: apis::captcha_verifications_api::GetResultParams) -> Result<models::CaptchaVerificationResult, Error> {
        apis::captcha_verifications_api::get_result(&self.configuration, params).await.map_err(Error::from)
    }
}

/// The resources of Analytics.
pub struct AnalyticsModule {
    pub server_events: AnalyticsServerEvents,
    pub websites: AnalyticsWebsites,
}

impl AnalyticsModule {
    pub(crate) fn new(configuration: Arc<Configuration>) -> Self {
        Self {
            server_events: AnalyticsServerEvents { configuration: configuration.clone() },
            websites: AnalyticsWebsites { configuration: configuration.clone() },
        }
    }
}

pub struct AnalyticsServerEvents {
    configuration: Arc<Configuration>,
}

impl AnalyticsServerEvents {
    pub async fn create_server_event_batch(&self, params: apis::analytics_server_events_api::CreateServerEventBatchParams) -> Result<models::AnalyticsServerEventBatchResult, Error> {
        apis::analytics_server_events_api::create_server_event_batch(&self.configuration, params).await.map_err(Error::from)
    }
}

pub struct AnalyticsWebsites {
    configuration: Arc<Configuration>,
}

impl AnalyticsWebsites {
    pub async fn get_website_realtime(&self, params: apis::analytics_websites_api::GetWebsiteRealtimeParams) -> Result<models::AnalyticsRealtime, Error> {
        apis::analytics_websites_api::get_website_realtime(&self.configuration, params).await.map_err(Error::from)
    }
    pub async fn get_website_stats_breakdowns(&self, params: apis::analytics_websites_api::GetWebsiteStatsBreakdownsParams) -> Result<models::AnalyticsStatsBreakdown, Error> {
        apis::analytics_websites_api::get_website_stats_breakdowns(&self.configuration, params).await.map_err(Error::from)
    }
    pub async fn get_website_stats_conversions(&self, params: apis::analytics_websites_api::GetWebsiteStatsConversionsParams) -> Result<models::AnalyticsStatsConversions, Error> {
        apis::analytics_websites_api::get_website_stats_conversions(&self.configuration, params).await.map_err(Error::from)
    }
    pub async fn get_website_stats_overview(&self, params: apis::analytics_websites_api::GetWebsiteStatsOverviewParams) -> Result<models::AnalyticsStatsOverview, Error> {
        apis::analytics_websites_api::get_website_stats_overview(&self.configuration, params).await.map_err(Error::from)
    }
    pub async fn get_website_stats_timeseries(&self, params: apis::analytics_websites_api::GetWebsiteStatsTimeseriesParams) -> Result<models::AnalyticsStatsTimeseries, Error> {
        apis::analytics_websites_api::get_website_stats_timeseries(&self.configuration, params).await.map_err(Error::from)
    }
    pub async fn get_websites(&self, params: apis::analytics_websites_api::GetWebsitesParams) -> Result<models::AnalyticsWebsitesPage, Error> {
        apis::analytics_websites_api::get_websites(&self.configuration, params).await.map_err(Error::from)
    }
}

/// The resources of Monitoring.
pub struct MonitoringModule {
    pub monitors: MonitoringMonitors,
}

impl MonitoringModule {
    pub(crate) fn new(configuration: Arc<Configuration>) -> Self {
        Self {
            monitors: MonitoringMonitors { configuration: configuration.clone() },
        }
    }
}

pub struct MonitoringMonitors {
    configuration: Arc<Configuration>,
}

impl MonitoringMonitors {
    pub async fn ping_heartbeat(&self, params: apis::monitoring_monitors_api::PingHeartbeatParams) -> Result<(), Error> {
        apis::monitoring_monitors_api::ping_heartbeat(&self.configuration, params).await.map_err(Error::from)
    }
}

/// The resources of TaxValidation.
pub struct TaxValidationModule {
    pub validations: TaxValidationValidations,
    pub schedules: TaxValidationSchedules,
    pub validation_results: TaxValidationValidationResults,
}

impl TaxValidationModule {
    pub(crate) fn new(configuration: Arc<Configuration>) -> Self {
        Self {
            validations: TaxValidationValidations { configuration: configuration.clone() },
            schedules: TaxValidationSchedules { configuration: configuration.clone() },
            validation_results: TaxValidationValidationResults { configuration: configuration.clone() },
        }
    }
}

pub struct TaxValidationValidations {
    configuration: Arc<Configuration>,
}

impl TaxValidationValidations {
    pub async fn create_validation(&self, params: apis::tax_validation_validations_api::CreateValidationParams) -> Result<models::TaxValidationValidation, Error> {
        apis::tax_validation_validations_api::create_validation(&self.configuration, params).await.map_err(Error::from)
    }
    pub async fn create_validation_batch(&self, params: apis::tax_validation_validations_api::CreateValidationBatchParams) -> Result<Vec<models::TaxValidationValidation>, Error> {
        apis::tax_validation_validations_api::create_validation_batch(&self.configuration, params).await.map_err(Error::from)
    }
}

pub struct TaxValidationSchedules {
    configuration: Arc<Configuration>,
}

impl TaxValidationSchedules {
    pub async fn create_schedule(&self, params: apis::tax_validation_schedules_api::CreateScheduleParams) -> Result<models::TaxValidationSchedule, Error> {
        apis::tax_validation_schedules_api::create_schedule(&self.configuration, params).await.map_err(Error::from)
    }
    pub async fn delete_schedule(&self, params: apis::tax_validation_schedules_api::DeleteScheduleParams) -> Result<(), Error> {
        apis::tax_validation_schedules_api::delete_schedule(&self.configuration, params).await.map_err(Error::from)
    }
}

pub struct TaxValidationValidationResults {
    configuration: Arc<Configuration>,
}

impl TaxValidationValidationResults {
    pub async fn get_validation_result(&self, params: apis::tax_validation_validation_results_api::GetValidationResultParams) -> Result<models::TaxValidationValidationResult, Error> {
        apis::tax_validation_validation_results_api::get_validation_result(&self.configuration, params).await.map_err(Error::from)
    }
}

/// The resources of Platform.
pub struct PlatformModule {
    pub projects: PlatformProjects,
    pub events: PlatformEvents,
}

impl PlatformModule {
    pub(crate) fn new(configuration: Arc<Configuration>) -> Self {
        Self {
            projects: PlatformProjects { configuration: configuration.clone() },
            events: PlatformEvents { configuration: configuration.clone() },
        }
    }
}

pub struct PlatformProjects {
    configuration: Arc<Configuration>,
}

impl PlatformProjects {
    pub async fn get_projects(&self, params: apis::platform_projects_api::GetProjectsParams) -> Result<models::PlatformProjectsPage, Error> {
        apis::platform_projects_api::get_projects(&self.configuration, params).await.map_err(Error::from)
    }
}

pub struct PlatformEvents {
    configuration: Arc<Configuration>,
}

impl PlatformEvents {
    pub async fn get_events(&self, params: apis::platform_events_api::GetEventsParams) -> Result<models::PlatformEventsPage, Error> {
        apis::platform_events_api::get_events(&self.configuration, params).await.map_err(Error::from)
    }
    pub async fn get_events_of_agency(&self, params: apis::platform_events_api::GetEventsOfAgencyParams) -> Result<models::PlatformEventsPage, Error> {
        apis::platform_events_api::get_events_of_agency(&self.configuration, params).await.map_err(Error::from)
    }
    pub async fn get_events_of_project(&self, params: apis::platform_events_api::GetEventsOfProjectParams) -> Result<models::PlatformEventsPage, Error> {
        apis::platform_events_api::get_events_of_project(&self.configuration, params).await.map_err(Error::from)
    }
}

/// The SDK version, also sent in the User-Agent.
pub const VERSION: &str = "0.0.1-beta.6";
pub(crate) const API_VERSION: &str = "0.0.1-beta.6";
