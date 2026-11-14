use crate::{models::voice_sessions::VoiceChannel, schema::voice_sessions::dsl::*, PgPool};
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
