use chrono::{DateTime, Utc};
use diesel::deserialize::{self, FromSql};
use diesel::pg::{Pg, PgValue};
use diesel::prelude::*;
use diesel::serialize::{self, Output, ToSql};
use diesel::sql_types::Text;
use diesel::{AsExpression, FromSqlRow};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, AsExpression, FromSqlRow)]
#[diesel(sql_type = Text)]
pub enum VoiceSessionStatus {
    Pending,
    Active,
    Ended,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, AsExpression, FromSqlRow)]
#[diesel(sql_type = Text)]
pub enum VoiceChannel {
    Phone,
    Desktop,
    Mobile,
}

impl VoiceChannel {
    fn as_str(self) -> &'static str {
        match self {
            Self::Phone => "phone",
            Self::Desktop => "desktop",
            Self::Mobile => "mobile",
        }
    }

    fn from_label(label: &str) -> deserialize::Result<Self> {
        match label {
            "phone" => Ok(Self::Phone),
            "desktop" => Ok(Self::Desktop),
            "mobile" => Ok(Self::Mobile),
            _ => Err(format!("unknown voice channel: {label:?}").into()),
        }
    }
}

impl VoiceSessionStatus {
    fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Active => "active",
            Self::Ended => "ended",
            Self::Failed => "failed",
        }
    }

    fn from_label(label: &str) -> deserialize::Result<Self> {
        match label {
            "pending" => Ok(Self::Pending),
            "active" => Ok(Self::Active),
            "ended" => Ok(Self::Ended),
            "failed" => Ok(Self::Failed),
            _ => Err(format!("unknown voice session status: {label:?}").into()),
        }
    }
}

impl FromSql<Text, Pg> for VoiceChannel {
    fn from_sql(value: PgValue<'_>) -> deserialize::Result<Self> {
        Self::from_label(std::str::from_utf8(value.as_bytes())?)
    }
}

impl ToSql<Text, Pg> for VoiceChannel {
    fn to_sql<'b>(&'b self, out: &mut Output<'b, '_, Pg>) -> serialize::Result {
        <str as ToSql<Text, Pg>>::to_sql(self.as_str(), out)
    }
}

impl FromSql<Text, Pg> for VoiceSessionStatus {
    fn from_sql(value: PgValue<'_>) -> deserialize::Result<Self> {
        Self::from_label(std::str::from_utf8(value.as_bytes())?)
    }
}

impl ToSql<Text, Pg> for VoiceSessionStatus {
    fn to_sql<'b>(&'b self, out: &mut Output<'b, '_, Pg>) -> serialize::Result {
        <str as ToSql<Text, Pg>>::to_sql(self.as_str(), out)
    }
}

#[derive(Queryable, Selectable)]
#[diesel(table_name = crate::schema::voice_sessions)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct VoiceSession {
    pub id: Uuid,
    pub channel: VoiceChannel,
    pub status: VoiceSessionStatus,
    pub twilio_account_sid: Option<String>,
    pub twilio_call_sid: Option<String>,
    pub started_at: Option<DateTime<Utc>>,
    pub ended_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}
