use gpui_kit::{AppContext, Context, SharedString, Window};
use plonk_model::models;

use super::{
    choice::{Choice, copy},
    model::Listing,
    panel::Panel,
    store::key,
};

impl Panel {
    pub(super) fn list_models(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(provider) = self.provider() else {
            return;
        };
        let secret = key(&self.home, provider.key_env);
        self.model.listing = Listing::Asking;
        cx.notify();
        let asked = cx.background_spawn(async move {
            let mut ids = Vec::new();
            models(provider, secret.as_deref(), &mut |id| {
                ids.push(id.to_owned());
            })
            .map(|()| ids)
            .map_err(|error| error.to_string())
        });
        cx.spawn_in(window, async move |panel, cx| {
            let found = asked.await;
            let _ = panel.update_in(cx, |panel, window, cx| {
                panel.models_listed(provider.id, found, window, cx);
            });
        })
        .detach();
    }

    fn models_listed(
        &mut self,
        id: &str,
        found: Result<Vec<String>, String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.provider().is_none_or(|now| now.id != id) {
            return;
        }
        self.model.listing = match found {
            Ok(mut ids) => {
                ids.sort_unstable();
                let items = ids
                    .into_iter()
                    .map(|id| {
                        let id = SharedString::from(id);
                        Choice::new(copy(&id), id, "")
                    })
                    .collect::<Vec<_>>();
                self.model.list.update(cx, |list, cx| {
                    list.set_items(Choice::searchable(items), window, cx);
                });
                Listing::Known
            }
            Err(error) => Listing::Failed(error.into()),
        };
        cx.notify();
    }
}
