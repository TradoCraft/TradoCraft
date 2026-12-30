//! Quotation favorites management (`/favorites`): list, create, edit items & remarks, delete.

use leptos::ev::SubmitEvent;
use leptos::prelude::*;
use leptos_router::components::A;
use rust_decimal::Decimal;
use tradocraft_api_client::favorites::{
    Favorite, FavoriteInput, FavoriteItemInput, FavoriteRemark, FavoriteRemarkInput,
    FavoriteSummary, ListFavoritesParams,
};
use tradocraft_api_client::products::{ListProductsParams, Product};
use uuid::Uuid;

use crate::components::async_ops::{set_alive, spawn_api, RequestGuard};
use crate::components::chatter::format_timestamp;
use crate::components::feedback::{Feedback, FeedbackView};
use crate::components::inputs::parse_decimal_input;
use crate::components::shell::app_href;
use crate::pages::opt_trimmed;
use crate::state::AppContext;

#[component]
pub fn FavoritesPage() -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let search = RwSignal::new(String::new());
    let items = RwSignal::new(Vec::<FavoriteSummary>::new());
    let products = RwSignal::new(Vec::<Product>::new());
    let loading = RwSignal::new(false);
    let load_err = RwSignal::new(Option::<String>::None);
    let selected = RwSignal::new(Option::<Favorite>::None);
    let nonce = RwSignal::new(0_u64);
    let list_guard = RequestGuard::new();
    let detail_guard = RequestGuard::new();
    let fb = Feedback::new();
    let busy = RwSignal::new(0_u32);

    let new_name = RwSignal::new(String::new());
    let new_prod = RwSignal::new(String::new());
    let new_qty = RwSignal::new("1".to_string());
    let new_prod_rem = RwSignal::new(String::new());
    let new_cust_lang = RwSignal::new("nl".to_string());
    let new_cust_rem = RwSignal::new(String::new());

    let remark_item_id = RwSignal::new(String::new());
    let remark_lang = RwSignal::new("nl".to_string());
    let remark_text = RwSignal::new(String::new());
    let remark_overwrite = RwSignal::new(true);

    Effect::new(move |_| {
        if ctx.session.with(|s| s.is_none()) {
            return;
        }
        spawn_api(
            ctx,
            move |c| async move {
                c.list_products(&ListProductsParams::new().active(true).limit(200))
                    .await
            },
            move |res| {
                if let Ok(p) = res {
                    if new_prod.get_untracked().is_empty()
                        && let Some(first) = p.items.first()
                    {
                        set_alive(new_prod, first.id.to_string());
                    }
                    set_alive(products, p.items);
                }
            },
        );
    });

    Effect::new(move |_| {
        nonce.get();
        let q = search.get();
        if ctx.session.with(|s| s.is_none()) {
            return;
        }
        let token = list_guard.bump();
        loading.set(true);
        let params = ListFavoritesParams {
            q: opt_trimmed(&q),
            limit: Some(100),
            offset: Some(0),
        };
        spawn_api(
            ctx,
            move |c| async move { c.list_favorites(&params).await },
            move |res| {
                if !list_guard.is_current(token) {
                    return;
                }
                set_alive(loading, false);
                match res {
                    Ok(v) => {
                        set_alive(items, v);
                        set_alive(load_err, None);
                    }
                    Err(e) => {
                        set_alive(load_err, Some(e.user_message()));
                    }
                }
            },
        );
    });

    let open_favorite = move |id: Uuid| {
        let token = detail_guard.bump();
        spawn_api(
            ctx,
            move |c| async move { c.get_favorite(id).await },
            move |res| {
                if !detail_guard.is_current(token) {
                    return;
                }
                match res {
                    Ok(f) => {
                        if let Some(first) = f.items.first() {
                            set_alive(remark_item_id, first.id.to_string());
                        }
                        set_alive(selected, Some(f));
                    }
                    Err(e) => {
                        fb.fail(e.user_message());
                    }
                }
            },
        );
    };

    let on_create = move |ev: SubmitEvent| {
        ev.prevent_default();
        let name = new_name.get_untracked().trim().to_string();
        if name.is_empty() {
            fb.fail("Favorite name is required.");
            return;
        }
        let Ok(product_id) = Uuid::parse_str(new_prod.get_untracked().trim()) else {
            fb.fail("Valid main product ID is required.");
            return;
        };
        // An empty field means one; anything else must be a number, not silently one.
        let raw_qty = new_qty.get_untracked();
        let qty = if raw_qty.trim().is_empty() {
            Decimal::ONE
        } else {
            match parse_decimal_input(&raw_qty) {
                Some(qty) => qty,
                None => {
                    fb.fail("Quantity must be a number.");
                    return;
                }
            }
        };
        let remarks = opt_trimmed(&new_cust_rem.get_untracked())
            .map(|text| {
                vec![FavoriteRemark {
                    language: new_cust_lang.get_untracked().trim().to_string(),
                    text,
                }]
            })
            .unwrap_or_default();
        let input = FavoriteInput {
            name,
            items: vec![FavoriteItemInput {
                id: None,
                product_id,
                quantity: qty,
                section: None,
                comment: None,
                parent_position: None,
                percent_of_parent: None,
                percent_base: None,
                production_remark: new_prod_rem.get_untracked().trim().to_string(),
                remarks,
            }],
        };
        busy.update(|b| *b += 1);
        spawn_api(
            ctx,
            move |c| async move { c.create_favorite(&input).await },
            move |res| {
                busy.try_update(|b| *b = b.saturating_sub(1));
                match res {
                    Ok(f) => {
                        fb.ok(format!("Created favorite '{}'.", f.name));
                        set_alive(new_name, String::new());
                        set_alive(new_prod_rem, String::new());
                        set_alive(new_cust_rem, String::new());
                        let first_item = f
                            .items
                            .first()
                            .map(|i| i.id.to_string())
                            .unwrap_or_default();
                        set_alive(remark_item_id, first_item);
                        set_alive(selected, Some(f));
                        nonce.try_update(|n| *n = n.wrapping_add(1));
                    }
                    Err(e) => {
                        fb.fail(e.user_message());
                    }
                }
            },
        );
    };

    let on_save_remark = move |ev: SubmitEvent| {
        ev.prevent_default();
        let Ok(item_id) = Uuid::parse_str(remark_item_id.get_untracked().trim()) else {
            fb.fail("Select a favorite item.");
            return;
        };
        let lang = remark_lang.get_untracked().trim().to_string();
        if lang.is_empty() {
            fb.fail("Language is required.");
            return;
        }
        let req = FavoriteRemarkInput {
            text: remark_text.get_untracked(),
            overwrite: remark_overwrite.get_untracked(),
        };
        busy.update(|b| *b += 1);
        spawn_api(
            ctx,
            move |c| async move { c.update_favorite_item_remark(item_id, &lang, &req).await },
            move |res| {
                busy.try_update(|b| *b = b.saturating_sub(1));
                match res {
                    Ok(f) => {
                        fb.ok("Updated item remark.");
                        // Another favorite may have been opened meanwhile: the form is about that one.
                        selected.try_update(|s| {
                            if s.as_ref().is_some_and(|s| s.id == f.id) {
                                *s = Some(f);
                            }
                        });
                        nonce.try_update(|n| *n = n.wrapping_add(1));
                    }
                    Err(e) => {
                        fb.fail(e.user_message());
                    }
                }
            },
        );
    };

    view! {
        <div data-target="favorites-page" class="tc-stack-md">
            <div class="tc-page-header">
                <div>
                    <div class="tc-mb-xs">
                        <A href=app_href("/quotations") attr:class="tc-btn tc-btn-ghost tc-btn-sm">"← Quotations"</A>
                    </div>
                    <h1 class="tc-page-title">"Quotation favorites"</h1>
                    <p class="tc-page-subtitle">"Reusable product + option bundles with localized customer remarks."</p>
                </div>
            </div>
            <FeedbackView fb prefix="favorites" />

            <div class="tc-card">
                <div class="tc-toolbar">
                    <input
                        class="tc-input"
                        type="search"
                        data-target="favorites-search"
                        placeholder="Search favorites…"
                        prop:value=move || search.get()
                        on:input=move |ev| search.set(event_target_value(&ev))
                    />
                    <button type="button" class="tc-btn" data-target="favorites-refresh"
                        on:click=move |_| { nonce.try_update(|n| *n = n.wrapping_add(1)); }>"Refresh"</button>
                </div>
                {move || load_err.get().map(|m| view! {
                    <div class="tc-alert-error" role="alert">{m}</div>
                })}
                <Show when=move || loading.get()><p class="tc-muted">"Loading favorites…"</p></Show>
                <table class="tc-table" data-target="favorites-table">
                    <thead><tr><th>"Name"</th><th>"Main product"</th><th>"Options"</th><th>"Languages"</th><th>"Updated"</th><th>"Actions"</th></tr></thead>
                    <tbody>
                        {move || items.get().into_iter().map(|f| {
                            let id = f.id;
                            view! {
                                <tr>
                                    <td>
                                        <button type="button" class="tc-link" data-target=format!("favorite-open-{id}")
                                            on:click=move |_| open_favorite(id)>{f.name.clone()}</button>
                                    </td>
                                    <td class="tc-mono">{format!("{} · {}", f.main_product_code, f.main_product_name)}</td>
                                    <td class="tc-num">{f.option_count}</td>
                                    <td>{f.languages.join(", ")}</td>
                                    <td>{format_timestamp(f.updated_at)}</td>
                                    <td>
                                        <button type="button" class="tc-btn tc-btn-sm tc-btn-danger"
                                            data-target=format!("favorite-delete-{id}")
                                            disabled={move || busy.get() > 0}
                                            on:click=move |_| {
                                                busy.update(|b| *b += 1);
                                                spawn_api(
                                                    ctx,
                                                    move |c| async move { c.delete_favorite(id).await },
                                                    move |res| {
                                                        busy.try_update(|b| *b = b.saturating_sub(1));
                                                        match res {
                                                            Ok(()) => {
                                                                fb.ok("Favorite deleted.");
                                                                if selected.with_untracked(|s| s.as_ref().is_some_and(|x| x.id == id)) {
                                                                    set_alive(selected, None);
                                                                }
                                                                nonce.try_update(|n| *n = n.wrapping_add(1));
                                                            }
                                                            Err(e) => { fb.fail(e.user_message()); }
                                                        }
                                                    },
                                                );
                                            }
                                        >"Delete"</button>
                                    </td>
                                </tr>
                            }
                        }).collect_view()}
                    </tbody>
                </table>
            </div>

            {move || selected.get().map(|f| {
                let items_list = f.items.clone();
                view! {
                    <div class="tc-card" data-target="favorite-detail">
                        <h2>{f.name.clone()}</h2>
                        <table class="tc-table">
                            <thead><tr><th>"#"</th><th>"Product"</th><th>"Qty"</th><th>"Production remark"</th><th>"Customer remarks"</th></tr></thead>
                            <tbody>
                                {items_list.iter().map(|it| view! {
                                    <tr>
                                        <td>{it.position}</td>
                                        <td class="tc-mono">{format!("{} · {}", it.product_code, it.product_name)}</td>
                                        <td class="tc-num">{it.quantity.to_string()}</td>
                                        <td>{it.production_remark.clone()}</td>
                                        <td>{it.remarks.iter().map(|r| format!("{}: {}", r.language, r.text)).collect::<Vec<_>>().join(" | ")}</td>
                                    </tr>
                                }).collect_view()}
                            </tbody>
                        </table>
                        <form class="tc-form" data-target="favorite-remark-form" on:submit=on_save_remark>
                            <div class="tc-form-row">
                                <label class="tc-field"><span>"Item"</span>
                                    <select class="tc-select" data-target="fav-remark-item"
                                        on:change=move |ev| remark_item_id.set(event_target_value(&ev))>
                                        {items_list.clone().into_iter().map(|it| {
                                            let id = it.id.to_string();
                                            let id_cmp = id.clone();
                                            let lbl = format!("#{} {}", it.position, it.product_code);
                                            view! { <option value=id selected=move || remark_item_id.get() == id_cmp>{lbl}</option> }
                                        }).collect_view()}
                                    </select></label>
                                <label class="tc-field"><span>"Language"</span>
                                    <input class="tc-input" data-target="fav-remark-lang" prop:value=move || remark_lang.get()
                                        on:input=move |ev| remark_lang.set(event_target_value(&ev)) /></label>
                                <label class="tc-field"><span>"Remark text"</span>
                                    <input class="tc-input" data-target="fav-remark-text" prop:value=move || remark_text.get()
                                        on:input=move |ev| remark_text.set(event_target_value(&ev)) /></label>
                                <label class="tc-field">
                                    <input type="checkbox" prop:checked=move || remark_overwrite.get()
                                        on:change=move |ev| remark_overwrite.set(event_target_checked(&ev)) />
                                    <span>"Overwrite"</span>
                                </label>
                            </div>
                            <div class="tc-form-actions">
                                <button type="submit" class="tc-btn tc-btn-primary" data-target="fav-remark-save"
                                    disabled={move || busy.get() > 0}>"Save remark"</button>
                            </div>
                        </form>
                    </div>
                }
            })}

            <div class="tc-card" data-target="favorite-create-card">
                <h2>"New favorite"</h2>
                <form class="tc-form" data-target="favorite-create-form" on:submit=on_create>
                    <div class="tc-form-row">
                        <label class="tc-field"><span>"Name *"</span>
                            <input class="tc-input" data-target="fav-new-name" prop:value=move || new_name.get()
                                on:input=move |ev| new_name.set(event_target_value(&ev)) /></label>
                        <label class="tc-field"><span>"Main product *"</span>
                            <select class="tc-select" data-target="fav-new-product"
                                on:change=move |ev| new_prod.set(event_target_value(&ev))>
                                <option value="">"Select product…"</option>
                                {move || products.get().into_iter().map(|p| {
                                    let id = p.id.to_string();
                                    view! { <option value=id.clone() selected=move || new_prod.get() == id>{format!("{} · {}", p.code, p.name)}</option> }
                                }).collect_view()}
                            </select></label>
                        <label class="tc-field"><span>"Qty"</span>
                            <input class="tc-input" data-target="fav-new-qty" prop:value=move || new_qty.get()
                                on:input=move |ev| new_qty.set(event_target_value(&ev)) /></label>
                    </div>
                    <div class="tc-form-row">
                        <label class="tc-field"><span>"Production remark"</span>
                            <input class="tc-input" data-target="fav-new-prod-remark" prop:value=move || new_prod_rem.get()
                                on:input=move |ev| new_prod_rem.set(event_target_value(&ev)) /></label>
                        <label class="tc-field"><span>"Remark language"</span>
                            <input class="tc-input" data-target="fav-new-lang" prop:value=move || new_cust_lang.get()
                                on:input=move |ev| new_cust_lang.set(event_target_value(&ev)) /></label>
                        <label class="tc-field"><span>"Customer remark"</span>
                            <input class="tc-input" data-target="fav-new-cust-remark" prop:value=move || new_cust_rem.get()
                                on:input=move |ev| new_cust_rem.set(event_target_value(&ev)) /></label>
                    </div>
                    <div class="tc-form-actions">
                        <button type="submit" class="tc-btn tc-btn-primary" data-target="fav-new-submit"
                            disabled={move || busy.get() > 0}>"Create favorite"</button>
                    </div>
                </form>
            </div>
        </div>
    }
}
