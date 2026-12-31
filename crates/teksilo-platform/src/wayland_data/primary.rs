// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 FernTech

//! The primary selection (`zwp_primary_selection_device_manager_v1`): what
//! the user last selected, pasted with the middle button.
//!
//! It is a second selection beside the clipboard, with objects of its own,
//! and a compositor may not offer it at all (GNOME lets the user switch it
//! off). The device is bound here, on the hub's seat and queue, for the same
//! reasons the clipboard's is: the selection goes to the client with keyboard
//! focus, and `set_selection` takes the serial of an input event.
//!
//! # One payload, whichever source is asked
//!
//! Every new selection makes a new source, so other clients hear of it. A
//! compositor may refuse one without a word (Mutter ignores a serial that is
//! not newer than the one the primary selection it holds was set with), and
//! the source of ours it kept is then still the primary selection. Unlike the
//! clipboard, where an older copy stays what it was, the primary selection
//! means "what is selected now": every source of ours the compositor has not
//! cancelled serves the newest payload.

use std::any::Any;
use std::os::fd::{AsFd, OwnedFd};
use std::sync::Arc;

use wayland_client::globals::GlobalList;
use wayland_client::protocol::wl_seat::WlSeat;
use wayland_client::{Connection, Dispatch, Proxy, QueueHandle};
use wayland_protocols::wp::primary_selection::zv1::client::zwp_primary_selection_device_manager_v1::ZwpPrimarySelectionDeviceManagerV1 as Manager;
use wayland_protocols::wp::primary_selection::zv1::client::zwp_primary_selection_device_v1::{
    EVT_DATA_OFFER_OPCODE, Event as DeviceEvent, ZwpPrimarySelectionDeviceV1 as Device,
};
use wayland_protocols::wp::primary_selection::zv1::client::zwp_primary_selection_offer_v1::{
    Event as OfferEvent, ZwpPrimarySelectionOfferV1 as Offer,
};
use wayland_protocols::wp::primary_selection::zv1::client::zwp_primary_selection_source_v1::{
    Event as SourceEvent, ZwpPrimarySelectionSourceV1 as Source,
};

use super::{HubState, OfferMimes, Payload, SelectionView, io};

/// Sources of ours kept while the compositor has not cancelled them; see
/// [`super::MAX_OWNED_SOURCES`].
const MAX_SOURCES: usize = 8;

/// The primary selection's half of the hub's state.
#[derive(Default)]
pub(crate) struct PrimaryState {
    /// `None`: the compositor has no primary selection.
    device: Option<(Manager, Device)>,
    /// The compositor's current primary selection, as last announced to us.
    offer: Option<Offer>,
    /// The sources we set that the compositor has not cancelled, oldest first.
    sources: Vec<Source>,
    /// What every source of ours serves, and what its owner keeps alongside.
    own: Option<(Payload, Arc<dyn Any + Send + Sync>)>,
}

impl PrimaryState {
    /// Bind the primary selection of `seat`, when the compositor has one.
    pub(super) fn bind(globals: &GlobalList, seat: &WlSeat, qh: &QueueHandle<HubState>) -> Self {
        let device = globals
            .bind::<Manager, _, _>(qh, 1..=1, ())
            .ok()
            .map(|manager| {
                let device = manager.get_device(seat, qh, ());
                (manager, device)
            });
        Self {
            device,
            ..Self::default()
        }
    }
}

#[cfg_attr(
    not(feature = "clipboard"),
    allow(
        dead_code,
        reason = "the clipboard half of the hub, used when the `clipboard` feature is on"
    )
)]
impl HubState {
    /// Whether the compositor has a primary selection.
    pub(crate) fn primary_supported(&self) -> bool {
        self.primary.device.is_some()
    }

    /// The primary selection as this process sees it.
    pub(crate) fn primary(&self) -> SelectionView {
        if !self.primary.sources.is_empty()
            && let Some((_, owner_data)) = &self.primary.own
        {
            return SelectionView::Own(owner_data.clone());
        }
        match &self.primary.offer {
            Some(offer) => SelectionView::Foreign(
                offer
                    .data::<OfferMimes>()
                    .and_then(|mimes| mimes.lock().ok().map(|m| m.clone()))
                    .unwrap_or_default(),
            ),
            None => SelectionView::Empty,
        }
    }

    /// The identity of the offer another client's primary selection reached
    /// us with, if there is one.
    pub(crate) fn primary_offer_id(&self) -> Option<wayland_client::backend::ObjectId> {
        self.primary.offer.as_ref().map(Proxy::id)
    }

    /// Offer `payload` as the primary selection.
    pub(crate) fn set_primary(
        &mut self,
        payload: Payload,
        owner_data: Arc<dyn Any + Send + Sync>,
    ) -> Result<(), String> {
        let Some((manager, device)) = &self.primary.device else {
            return Err("the compositor has no primary selection".into());
        };
        let serial = self
            .serials
            .for_selection()
            .map_err(|err| format!("the primary selection cannot be set: {err}"))?;
        let source = manager.create_source(&self.qh, ());
        for (mime, _) in &payload {
            source.offer(mime.clone());
        }
        device.set_selection(Some(&source), serial);
        if self.primary.sources.len() == MAX_SOURCES {
            self.primary.sources.remove(0).destroy();
        }
        self.primary.sources.push(source);
        self.primary.own = Some((payload, owner_data));
        Ok(())
    }

    /// Ask the primary selection's owner to write `mime` into a pipe, and
    /// return the pipe's read end; see [`HubState::receive_selection`].
    pub(crate) fn receive_primary(&mut self, mime: &str) -> Result<OwnedFd, String> {
        let offer = self
            .primary
            .offer
            .as_ref()
            .ok_or_else(|| "the primary selection is empty".to_string())?;
        let (read, write) = io::pipe().map_err(|err| format!("cannot create a pipe: {err}"))?;
        offer.receive(mime.to_string(), write.as_fd());
        self.flush_receive()?;
        drop(write);
        Ok(read)
    }
}

impl Dispatch<Manager, ()> for HubState {
    fn event(
        _: &mut Self,
        _: &Manager,
        _: <Manager as Proxy>::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<Offer, OfferMimes> for HubState {
    fn event(
        _: &mut Self,
        _: &Offer,
        event: OfferEvent,
        mimes: &OfferMimes,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let OfferEvent::Offer { mime_type } = event
            && let Ok(mut mimes) = mimes.lock()
        {
            mimes.push(mime_type);
        }
    }
}

impl Dispatch<Source, ()> for HubState {
    fn event(
        state: &mut Self,
        source: &Source,
        event: SourceEvent,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            SourceEvent::Send { mime_type, fd } => {
                // A source we no longer keep has nothing to say: closing the
                // pipe gives the reader an empty answer at once.
                if !state.primary.sources.contains(source) {
                    return;
                }
                let bytes = state.primary.own.as_ref().and_then(|(payload, _)| {
                    payload
                        .iter()
                        .find(|(mime, _)| *mime == mime_type)
                        .map(|(_, bytes)| bytes.clone())
                });
                if let Some(bytes) = bytes {
                    io::serve_in_background(
                        fd,
                        bytes,
                        format!("the primary selection as {mime_type}"),
                    );
                }
            }
            SourceEvent::Cancelled => {
                state.primary.sources.retain(|kept| kept != source);
                source.destroy();
                if state.primary.sources.is_empty() {
                    state.primary.own = None;
                }
            }
            _ => {}
        }
    }
}

impl Dispatch<Device, ()> for HubState {
    fn event(
        state: &mut Self,
        _: &Device,
        event: DeviceEvent,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            // Introduces an offer; its MIME types follow on the offer itself,
            // and a `selection` then makes it the primary selection.
            DeviceEvent::DataOffer { .. } => {}
            DeviceEvent::Selection { id } => {
                if let Some(previous) = state.primary.offer.take()
                    && id.as_ref() != Some(&previous)
                {
                    previous.destroy();
                }
                state.primary.offer = id;
            }
            _ => {}
        }
    }

    wayland_client::event_created_child!(HubState, Device, [
        EVT_DATA_OFFER_OPCODE => (Offer, OfferMimes::default()),
    ]);
}
