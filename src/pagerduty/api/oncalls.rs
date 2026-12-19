use serde::Deserialize;
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

use crate::pagerduty::{EscalationLevel, EscalationPolicyId, OnCall, ScheduleId, UserId, UserRef};
use crate::people::Name;

use super::{Api, ApiError, Entry, Reference, id_of_its, whole_seconds_in_utc};

#[derive(Deserialize)]
struct OnCallsAnswer {
    oncalls: Vec<Entry<OnCallAnswer>>,
}

#[derive(Deserialize)]
struct OnCallAnswer {
    escalation_policy: Reference<EscalationPolicyId>,
    escalation_level: EscalationLevel,
    schedule: Option<Reference<ScheduleId>>,
    user: UserAnswer,
    #[serde(default, with = "time::serde::rfc3339::option")]
    start: Option<OffsetDateTime>,
    #[serde(default, with = "time::serde::rfc3339::option")]
    end: Option<OffsetDateTime>,
}

#[derive(Deserialize)]
struct UserAnswer {
    id: UserId,
    summary: Name,
}

impl From<OnCallAnswer> for OnCall {
    fn from(answer: OnCallAnswer) -> Self {
        Self {
            escalation_policy: answer.escalation_policy.id,
            level: answer.escalation_level,
            schedule: answer.schedule.map(|schedule| schedule.id),
            user: UserRef {
                id: answer.user.id,
                name: answer.user.summary,
            },
            start: answer.start,
            end: answer.end,
        }
    }
}

impl Api {
    pub async fn oncalls(
        &self,
        since: OffsetDateTime,
        until: OffsetDateTime,
    ) -> Result<Vec<OnCall>, ApiError> {
        let (since, until) = (whole_seconds_in_utc(since), whole_seconds_in_utc(until));
        let since = since.format(&Rfc3339).unwrap_or_default();
        let until = until.format(&Rfc3339).unwrap_or_default();
        let window = [("since", since.as_str()), ("until", until.as_str())];
        let pages: Vec<OnCallsAnswer> = self.every_page(&["oncalls"], &window).await?;
        Ok(pages
            .into_iter()
            .flat_map(|page| page.oncalls)
            .filter_map(|on_call| {
                on_call.read_or_else(|unreadable| {
                    tracing::warn!(
                        escalation_policy = id_of_its(unreadable, "escalation_policy"),
                        schedule = id_of_its(unreadable, "schedule"),
                        user = id_of_its(unreadable, "user"),
                        "pagerduty on-call entry that cannot be read skipped"
                    );
                })
            })
            .map(OnCall::from)
            .collect())
    }
}
