//! Speaking on a Google Cast / Google Home speaker: the speaker's default media receiver plays
//! the answer's MP3 from our small HTTP server; a stop request ends it early.

mod channel;
mod discover;
mod proto;
mod server;

pub use channel::insecure_config;
pub use discover::{discover, Speaker};

use std::time::{Duration, Instant};

use serde_json::{json, Value};

use crate::error::Result;
use channel::Channel;

/// The TLS port every Cast device listens on.
const CAST_PORT: u16 = 8009;
const NS_CONNECTION: &str = "urn:x-cast:com.google.cast.tp.connection";
const NS_HEARTBEAT: &str = "urn:x-cast:com.google.cast.tp.heartbeat";
const NS_RECEIVER: &str = "urn:x-cast:com.google.cast.receiver";
const NS_MEDIA: &str = "urn:x-cast:com.google.cast.media";
const RECEIVER: &str = "receiver-0";
/// The Default Media Receiver app.
const MEDIA_APP: &str = "CC1AD845";
const LAUNCH_TIMEOUT: Duration = Duration::from_secs(10);
/// The speaker drops a sender that stays silent for long; pinging every few seconds keeps it.
const PING_EVERY: Duration = Duration::from_secs(5);
const STATUS_POLL: Duration = Duration::from_millis(200);
/// Our MP3s are 48 kbit/s, so their length tells how long the playback takes.
const MP3_BITS_PER_SECOND: u64 = 48_000;
/// Time on top of the playback for the speaker to fetch the file and start.
const START_SLACK_SECONDS: u64 = 20;

fn payload(message: &proto::CastMessage) -> Value {
    serde_json::from_str(&message.payload).unwrap_or(Value::Null)
}

/// Waits for a message the predicate picks, answering heartbeats meanwhile.
fn wait_for(
    channel: &mut Channel,
    deadline: Instant,
    pick: impl Fn(&proto::CastMessage, &Value) -> Option<Value>,
) -> Result<Option<Value>> {
    while Instant::now() < deadline {
        let Some(message) = channel.recv()? else { continue };
        let body = payload(&message);
        if message.namespace == NS_HEARTBEAT && body["type"] == "PING" {
            channel.send(&message.source, NS_HEARTBEAT, r#"{"type":"PONG"}"#)?;
            continue;
        }
        if let Some(found) = pick(&message, &body) {
            return Ok(Some(found));
        }
    }
    Ok(None)
}

/// Starts the media receiver app and returns its transport id (None when it never came up).
fn launch_media_app(channel: &mut Channel) -> Result<Option<String>> {
    channel.send(RECEIVER, NS_CONNECTION, r#"{"type":"CONNECT"}"#)?;
    let launch = json!({"type": "LAUNCH", "appId": MEDIA_APP, "requestId": 1});
    channel.send(RECEIVER, NS_RECEIVER, &launch.to_string())?;
    let transport = wait_for(channel, Instant::now() + LAUNCH_TIMEOUT, |_, body| {
        body["status"]["applications"]
            .as_array()?
            .iter()
            .find(|app| app["appId"] == MEDIA_APP)
            .map(|app| app["transportId"].clone())
    })?;
    Ok(transport.and_then(|id| id.as_str().map(str::to_string)))
}

/// Follows the media status until the playback ends, the time runs out or `stop()` says so.
fn follow_playback(channel: &mut Channel, transport: &str, seconds: u64, stop: &dyn Fn() -> bool) -> Result<()> {
    let deadline = Instant::now() + Duration::from_secs(seconds);
    let (mut started, mut session, mut last_ping) = (false, Value::Null, Instant::now());
    while Instant::now() < deadline {
        if stop() {
            if !session.is_null() {
                let request = json!({"type": "STOP", "mediaSessionId": session, "requestId": 3});
                let _ = channel.send(transport, NS_MEDIA, &request.to_string());
            }
            break;
        }

        if last_ping.elapsed() > PING_EVERY {
            channel.send(RECEIVER, NS_HEARTBEAT, r#"{"type":"PING"}"#)?;
            last_ping = Instant::now();
        }

        let status = wait_for(channel, Instant::now() + STATUS_POLL, |message, body| {
            (message.namespace == NS_MEDIA && body["type"] == "MEDIA_STATUS").then(|| body["status"][0].clone())
        })?;
        let Some(status) = status else { continue };
        if !status["mediaSessionId"].is_null() {
            session = status["mediaSessionId"].clone();
        }
        match status["playerState"].as_str() {
            Some("PLAYING") | Some("BUFFERING") => started = true,
            Some("IDLE") if started => break,
            _ => {}
        }
    }
    Ok(())
}

/// Plays MP3 bytes on the speaker at `host` until it ends or `stop()` says so.
pub fn play(mp3: &[u8], name: &str, host: &str, stop: &dyn Fn() -> bool) -> Result<()> {
    if host.trim().is_empty() {
        return Err(server::not_found(name, host));
    }
    let ip = server::local_ip(host)?;
    let file_server = server::Server::start(ip, mp3.to_vec())?;
    let mut channel = Channel::connect(host).map_err(|_| server::not_found(name, host))?;

    let transport = launch_media_app(&mut channel)?.ok_or_else(|| server::not_found(name, host))?;
    channel.send(&transport, NS_CONNECTION, r#"{"type":"CONNECT"}"#)?;
    let load = json!({
        "type": "LOAD", "requestId": 2, "autoplay": true,
        "media": {"contentId": file_server.url, "streamType": "BUFFERED", "contentType": "audio/mpeg"}
    });
    channel.send(&transport, NS_MEDIA, &load.to_string())?;

    let seconds = mp3.len() as u64 * 8 / MP3_BITS_PER_SECOND + START_SLACK_SECONDS;
    follow_playback(&mut channel, &transport, seconds, stop)?;
    let _ = channel.send(&transport, NS_CONNECTION, r#"{"type":"CLOSE"}"#);
    drop(file_server);
    Ok(())
}
