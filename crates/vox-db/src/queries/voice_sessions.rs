use crate::models::voice_sessions::VoiceSessionStatus;
use crate::{models::voice_sessions::VoiceChannel, schema::voice_sessions::dsl::*, PgPool};
use diesel::sql_types::{Nullable, Timestamptz};
use diesel::ExpressionMethods;
use diesel::QueryDsl;
use diesel_async::RunQueryDsl;
use uuid::Uuid;

pub async fn get_or_create_twilio_session(
    db: &PgPool,
    account_id: &str,
    call_sid: &str,
    new_session_id: Uuid,
) -> Result<Uuid, Box<dyn std::error::Error + Send + Sync>> {
    let mut conn = db.get().await?;

    let session_id = diesel::insert_into(voice_sessions)
        .values((
            id.eq(new_session_id),
            channel.eq(VoiceChannel::Phone),
            twilio_account_sid.eq(account_id),
            twilio_call_sid.eq(call_sid),
        ))
        .on_conflict((twilio_account_sid, twilio_call_sid))
        .do_update()
        .set(twilio_call_sid.eq(call_sid))
        .returning(id)
        .get_result(&mut *conn)
        .await?;
    Ok(session_id)
}

pub async fn twilio_session_matches(
    db: &PgPool,
    session_id: Uuid,
    account_sid: &str,
    call_sid: &str,
) -> Result<bool, Box<dyn std::error::Error + Send + Sync>> {
    let mut conn = db.get().await?;
    let matching_session = voice_sessions
        .filter(id.eq(session_id))
        .filter(twilio_account_sid.eq(account_sid))
        .filter(twilio_call_sid.eq(call_sid));

    let matches = diesel::select(diesel::dsl::exists(matching_session))
        .get_result(&mut *conn)
        .await?;

    Ok(matches)
}

pub async fn update_session_status(
    db: &PgPool,
    session_id: Uuid,
    new_status: VoiceSessionStatus,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let mut conn = db.get().await?;
    let session = voice_sessions.filter(id.eq(session_id));
    let updated = match new_status {
        VoiceSessionStatus::Active => {
            diesel::update(session.filter(status.eq(VoiceSessionStatus::Pending)))
                .set((
                    status.eq(new_status),
                    started_at.eq(diesel::dsl::sql::<Nullable<Timestamptz>>(
                        "COALESCE(started_at, CURRENT_TIMESTAMP)",
                    )),
                ))
                .execute(&mut *conn)
                .await?
        }
        VoiceSessionStatus::Ended | VoiceSessionStatus::Failed => {
            diesel::update(session.filter(status.eq_any([
                VoiceSessionStatus::Pending,
                VoiceSessionStatus::Active,
                new_status,
            ])))
            .set((
                status.eq(new_status),
                ended_at.eq(diesel::dsl::sql::<Nullable<Timestamptz>>(
                    "COALESCE(ended_at, CURRENT_TIMESTAMP)",
                )),
            ))
            .execute(&mut *conn)
            .await?
        }
        VoiceSessionStatus::Pending => {
            diesel::update(session.filter(status.eq(VoiceSessionStatus::Pending)))
                .set(status.eq(new_status))
                .execute(&mut *conn)
                .await?
        }
    };

    if updated == 0 {
        return Err(diesel::result::Error::NotFound.into());
    }

    Ok(())
}
