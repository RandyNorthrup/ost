//! "You're in <title> on another device. Want to join on this one?"
//! (TASK-0399): the account's calls on its other devices, read from Teams'
//! user call store (api::active_calls), and the one call every window's
//! banner offers (other_device_call_json).
//!
//! Teams reads the store at start, when the app becomes active again and
//! on SlimCore's ActiveCallStart / ActiveCallEnd pushes. OST reads it at
//! sign-in, when its main window is activated, when a chat push says a
//! call started or ended (event_hub::call_activity), when its own call
//! starts or ends, and once a minute while signed in (the main window's
//! timer), as OST gets no SlimCore pushes.

use super::*;

impl qobject::Backend {
    pub fn refresh_other_device_calls(mut self: Pin<&mut Self>) {
        if !self.rust().signed_in || self.rust().other_device_reading {
            return;
        }
        self.as_mut().rust_mut().other_device_reading = true;
        let qt = self.qt_thread();
        runtime().spawn(async move {
            let calls = match async {
                let client = TeamsClient::new().await?;
                api::active_calls::user_calls(&client).await
            }
            .await
            {
                Ok(c) => Some(c),
                Err(e) => {
                    tracing::debug!("calls on other devices: {}", short_error(&e));
                    None
                }
            };
            let _ = qt.queue(move |mut this| {
                this.as_mut().rust_mut().other_device_reading = false;
                let Some(calls) = calls else { return };
                tracing::info!(calls = calls.len(), "calls on this account's devices");
                this.as_mut().rust_mut().other_device_calls = calls;
                this.as_mut().update_other_device_banner();
            });
        });
    }

    /// A call started or ended somewhere: read the store again shortly
    /// (the push comes before the store has the call).
    pub fn other_device_calls_changed(self: Pin<&mut Self>) {
        let qt = self.qt_thread();
        runtime().spawn(async move {
            tokio::time::sleep(std::time::Duration::from_secs(2)).await;
            let _ = qt.queue(|this| this.refresh_other_device_calls());
        });
    }

    pub fn dismiss_other_device_call(mut self: Pin<&mut Self>, id: &QString) {
        let id = id.to_string();
        if id.is_empty() {
            return;
        }
        self.as_mut().rust_mut().other_device_dismissed.insert(id);
        self.as_mut().update_other_device_banner();
    }

    /// The banner's call: the first call in the store that isn't ours here
    /// and wasn't dismissed.
    pub fn update_other_device_banner(mut self: Pin<&mut Self>) {
        // This device's calls by id: one we placed or joined, one we
        // answered (a 1:1 call has no thread to tell it by), and the main
        // meeting held while we're in one of its breakout rooms.
        let (placed, answered, held) = runtime().block_on(async {
            let slot = call_slot().lock().await;
            (
                slot.outgoing.as_ref().map(|c| c.call_id().to_string()),
                slot.active.as_ref().and_then(|c| c.call_id()),
                slot.held_main
                    .as_ref()
                    .map(|(c, _, _)| c.call_id().to_string()),
            )
        });
        let own_thread = if self.rust().call_state.is_empty() {
            String::new()
        } else {
            self.rust().call_thread_id.to_string()
        };
        let own_ids: Vec<&str> = [placed.as_deref(), answered.as_deref(), held.as_deref()]
            .into_iter()
            .flatten()
            .filter(|s| !s.is_empty())
            .collect();
        let own_threads: Vec<&str> = [own_thread.as_str()]
            .into_iter()
            .filter(|s| !s.is_empty())
            .collect();
        let json = api::active_calls::banner_call(
            &self.rust().other_device_calls,
            &own_ids,
            &own_threads,
            &self.rust().other_device_dismissed,
        )
        .and_then(|c| serde_json::to_string(c).ok())
        .unwrap_or_default();
        if self.rust().other_device_call_json.to_string() != json {
            self.as_mut()
                .set_other_device_call_json(QString::from(json.as_str()));
        }
    }
}
