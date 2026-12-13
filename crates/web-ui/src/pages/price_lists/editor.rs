//! Price list editor (`/price-lists/:id`): groups/chapters tree, line items, zones/languages,
//! export profiles, export plan preview, and PDF/XLSX rendering.

use std::collections::{BTreeMap, HashSet};
use std::str::FromStr;

use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_params_map;
use rust_decimal::Decimal;
use tradocraft_api_client::price_lists::{
    ExportPlanEntry, ExportPlanParams, PerChapterParams, PriceList, PriceListExport,
    PriceListExportInput, PriceListGroup, PriceListGroupInput, PriceListItem, PriceListItemInput,
    PriceListItemUpdate, PriceListZoneInput, RenderFormat, RenderPriceListParams,
};
use tradocraft_api_client::price_zones::PriceZone;
use tradocraft_api_client::products::{ListProductsParams, Product};
use uuid::Uuid;

use crate::components::async_ops::{set_alive, spawn_api, RequestGuard};
use crate::components::feedback::{Feedback, FeedbackView};
use crate::components::files::save_file;
use crate::components::inputs::{api_picker_search, DecimalInput, SearchPicker};
use crate::components::modal::{ConfirmDialog, Modal};
use crate::components::shell::app_href;
use crate::components::tabs::{resolve_active_segment, SegmentTab, SegmentedTabs};
use crate::pages::opt_trimmed;
use crate::state::AppContext;

pub fn editor_segments() -> Vec<SegmentTab> {
    vec![
        SegmentTab::new("groups", "Groups & Items"),
        SegmentTab::new("zones", "Zones & Languages"),
        SegmentTab::new("exports", "Exports & Render"),
    ]
}

#[derive(Clone)]
pub struct GroupNode {
    pub group: PriceListGroup,
    pub depth: usize,
}

/// Flattens groups depth-first in `(sort_order, id)` print order.
pub fn flatten_groups(groups: &[PriceListGroup]) -> Vec<GroupNode> {
    let mut by_parent: BTreeMap<Option<Uuid>, Vec<&PriceListGroup>> = BTreeMap::new();
    for g in groups {
        by_parent.entry(g.parent_id).or_default().push(g);
    }
    for children in by_parent.values_mut() {
        children.sort_by(|a, b| {
            a.sort_order
                .cmp(&b.sort_order)
                .then_with(|| a.id.cmp(&b.id))
        });
    }
    let mut out = Vec::with_capacity(groups.len());
    let mut visited = HashSet::new();
    fn walk(
        parent: Option<Uuid>,
        depth: usize,
        by_parent: &BTreeMap<Option<Uuid>, Vec<&PriceListGroup>>,
        visited: &mut HashSet<Uuid>,
        out: &mut Vec<GroupNode>,
    ) {
        if depth > 16 {
            return;
        }
        if let Some(children) = by_parent.get(&parent) {
            for g in children {
                if !visited.insert(g.id) {
                    continue;
                }
                out.push(GroupNode {
                    group: (*g).clone(),
                    depth,
                });
                walk(Some(g.id), depth + 1, by_parent, visited, out);
            }
        }
    }
    walk(None, 0, &by_parent, &mut visited, &mut out);
    out
}

pub fn pick_label(map: &BTreeMap<String, String>, preferred_lang: &str) -> String {
    if let Some(v) = map.get(preferred_lang)
        && !v.trim().is_empty()
    {
        return v.clone();
    }
    for v in map.values() {
        if !v.trim().is_empty() {
            return v.clone();
        }
    }
    "—".to_string()
}

pub fn collect_languages(ctx: AppContext, pl: &PriceList) -> Vec<String> {
    let mut langs = Vec::new();
    ctx.session.with_untracked(|s| {
        if let Some(auth) = s.as_ref() {
            for l in &auth.me.company.languages {
                if !langs.contains(l) {
                    langs.push(l.clone());
                }
            }
            if !auth.me.company.default_language.is_empty()
                && !langs.contains(&auth.me.company.default_language)
            {
                langs.insert(0, auth.me.company.default_language.clone());
            }
        }
    });
    for z in &pl.zones {
        for l in &z.languages {
            if !langs.contains(l) {
                langs.push(l.clone());
            }
        }
    }
    if langs.is_empty() {
        langs.extend(["nl".to_string(), "fr".to_string(), "en".to_string()]);
    }
    langs
}

/// `langs` plus every language `existing` already has a text in, so editing shows (and saves) a
/// text in a language that is no longer configured instead of dropping it: the server replaces
/// the whole text set on update.
fn with_existing_languages(
    mut langs: Vec<String>,
    existing: &BTreeMap<String, String>,
) -> Vec<String> {
    for lang in existing.keys() {
        if !langs.contains(lang) {
            langs.push(lang.clone());
        }
    }
    langs
}

#[derive(Clone)]
struct LangFieldDraft {
    lang: String,
    value: RwSignal<String>,
}

#[component]
pub fn PriceListEditorPage() -> impl IntoView {
    let ctx = expect_context::<AppContext>();
    let params = use_params_map();

    let list_id = Memo::new(move |_| {
        params.with(|p| p.get("id").and_then(|raw| Uuid::parse_str(raw.trim()).ok()))
    });

    let active_segment = RwSignal::new("groups".to_string());
    let price_list = RwSignal::new(Option::<PriceList>::None);
    let groups = RwSignal::new(Vec::<PriceListGroup>::new());
    let items = RwSignal::new(Vec::<PriceListItem>::new());
    let exports = RwSignal::new(Vec::<PriceListExport>::new());
    let all_zones = RwSignal::new(Vec::<PriceZone>::new());
    let plan = RwSignal::new(Vec::<ExportPlanEntry>::new());
    let plan_format = RwSignal::new(RenderFormat::Pdf);

    let loading = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let fb = Feedback::new();
    let reload = RwSignal::new(0_u64);
    let guard = RequestGuard::new();

    // Group create/edit modal state
    let group_modal_open = RwSignal::new(false);
    let editing_group_id = RwSignal::new(Option::<Uuid>::None);
    let group_parent_id = RwSignal::new(String::new());
    let group_sort_order = RwSignal::new("10".to_string());
    let group_gap_mm = RwSignal::new("0".to_string());
    let group_page_break = RwSignal::new(false);
    let group_show_title = RwSignal::new(true);
    let group_title_fields = RwSignal::new(Vec::<LangFieldDraft>::new());
    let delete_group_target = RwSignal::new(Option::<PriceListGroup>::None);

    // Item create/edit modal state
    let item_modal_open = RwSignal::new(false);
    let editing_item_id = RwSignal::new(Option::<Uuid>::None);
    let item_product = RwSignal::new(Option::<Product>::None);
    let item_fixed_label = RwSignal::new(String::new());
    let item_group_id = RwSignal::new(String::new());
    let item_sort_key = RwSignal::new(String::new());
    let item_net = RwSignal::new(false);
    let item_indicative = RwSignal::new(false);
    let item_price_on_request = RwSignal::new(false);
    let item_hidden = RwSignal::new(false);
    let item_desc_fields = RwSignal::new(Vec::<LangFieldDraft>::new());
    let delete_item_target = RwSignal::new(Option::<PriceListItem>::None);

    // Zone add selector
    let add_zone_id = RwSignal::new(String::new());

    // Export create/edit/per-chapter state
    let export_modal_open = RwSignal::new(false);
    let editing_export_id = RwSignal::new(Option::<Uuid>::None);
    let export_code = RwSignal::new(String::new());
    let export_name = RwSignal::new(String::new());
    let export_file_name = RwSignal::new(String::new());
    let export_sort_order = RwSignal::new("10".to_string());
    let export_group_ids = RwSignal::new(HashSet::<Uuid>::new());
    let delete_export_target = RwSignal::new(Option::<PriceListExport>::None);
    let per_chapter_open = RwSignal::new(false);
    let per_chapter_level = RwSignal::new("1".to_string());

    let can_read = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("price_lists.read"))
        })
    });
    let can_write = Memo::new(move |_| {
        ctx.session.with(|s| {
            s.as_ref()
                .is_some_and(|a| a.me.has_permission("price_lists.write"))
        })
    });

    Effect::new(move |_| {
        let Some(id) = list_id.get() else {
            return;
        };
        let _tick = reload.get();
        let fmt = plan_format.get();
        if !can_read.get() {
            return;
        }
        let token = guard.bump();
        loading.set(true);
        spawn_api(
            ctx,
            move |client| async move {
                let pl = client.get_price_list(id).await?;
                let grps = client.list_price_list_groups(id).await?;
                let itms = client.list_price_list_items(id).await?;
                let exps = client.list_price_list_exports(id).await?;
                let zs = client.list_price_zones().await.unwrap_or_default();
                let pln = client
                    .get_price_list_export_plan(id, &ExportPlanParams { format: Some(fmt) })
                    .await
                    .unwrap_or_default();
                Ok::<_, tradocraft_api_client::ApiError>((pl, grps, itms, exps, zs, pln))
            },
            move |res| {
                if !guard.is_current(token) {
                    return;
                }
                set_alive(loading, false);
                match res {
                    Ok((pl, grps, itms, exps, zs, pln)) => {
                        price_list.set(Some(pl));
                        groups.set(grps);
                        items.set(itms);
                        exports.set(exps);
                        all_zones.set(zs);
                        plan.set(pln);
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let open_group_modal = Callback::new(
        move |(existing, parent_default): (Option<PriceListGroup>, Option<Uuid>)| {
            let Some(pl) = price_list.get_untracked() else {
                return;
            };
            let langs = collect_languages(ctx, &pl);
            match existing {
                Some(g) => {
                    editing_group_id.set(Some(g.id));
                    group_parent_id.set(g.parent_id.map(|p| p.to_string()).unwrap_or_default());
                    group_sort_order.set(g.sort_order.to_string());
                    group_gap_mm.set(g.gap_mm.normalize().to_string());
                    group_page_break.set(g.page_break);
                    group_show_title.set(g.show_title);
                    group_title_fields.set(
                        with_existing_languages(langs, &g.title)
                            .into_iter()
                            .map(|lang| LangFieldDraft {
                                value: RwSignal::new(
                                    g.title.get(&lang).cloned().unwrap_or_default(),
                                ),
                                lang,
                            })
                            .collect(),
                    );
                }
                None => {
                    editing_group_id.set(None);
                    group_parent_id.set(parent_default.map(|p| p.to_string()).unwrap_or_default());
                    let max_sort = groups
                        .get_untracked()
                        .into_iter()
                        .filter(|g| g.parent_id == parent_default)
                        .map(|g| g.sort_order)
                        .max()
                        .unwrap_or(0);
                    group_sort_order.set((max_sort + 10).to_string());
                    group_gap_mm.set("0".to_string());
                    group_page_break.set(false);
                    group_show_title.set(true);
                    group_title_fields.set(
                        langs
                            .into_iter()
                            .map(|lang| LangFieldDraft {
                                lang,
                                value: RwSignal::new(String::new()),
                            })
                            .collect(),
                    );
                }
            }
            group_modal_open.set(true);
        },
    );

    let save_group = Callback::new(move |()| {
        let Some(id) = list_id.get_untracked() else {
            return;
        };
        let mut title = BTreeMap::new();
        for f in group_title_fields.get_untracked() {
            let v = f.value.get_untracked().trim().to_string();
            if !v.is_empty() {
                title.insert(f.lang, v);
            }
        }
        if title.is_empty() {
            fb.fail("Enter a group title in at least one language.");
            return;
        }
        let sort_order = group_sort_order
            .get_untracked()
            .trim()
            .parse::<i32>()
            .unwrap_or(10);
        let gap_mm =
            opt_trimmed(&group_gap_mm.get_untracked()).and_then(|s| Decimal::from_str(&s).ok());
        let parent_id = group_parent_id.get_untracked().trim().parse::<Uuid>().ok();
        let req = PriceListGroupInput {
            parent_id,
            sort_order,
            title,
            page_break: group_page_break.get_untracked(),
            show_title: group_show_title.get_untracked(),
            gap_mm,
        };
        let edit_id = editing_group_id.get_untracked();
        busy.set(true);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move {
                match edit_id {
                    Some(gid) => client.update_price_list_group(id, gid, &req).await,
                    None => client.create_price_list_group(id, &req).await,
                }
            },
            move |res| {
                set_alive(busy, false);
                match res {
                    Ok(_) => {
                        group_modal_open.set(false);
                        fb.ok("Saved group.");
                        reload.update(|n| *n += 1);
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let confirm_delete_group = Callback::new(move |()| {
        let Some(id) = list_id.get_untracked() else {
            return;
        };
        let Some(g) = delete_group_target.get_untracked() else {
            return;
        };
        busy.set(true);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move { client.delete_price_list_group(id, g.id).await },
            move |res| {
                set_alive(busy, false);
                delete_group_target.set(None);
                match res {
                    Ok(()) => {
                        fb.ok("Deleted group.");
                        reload.update(|n| *n += 1);
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let open_item_modal = Callback::new(move |existing: Option<PriceListItem>| {
        let Some(pl) = price_list.get_untracked() else {
            return;
        };
        let langs = collect_languages(ctx, &pl);
        let default_gid = groups
            .get_untracked()
            .first()
            .map(|g| g.id.to_string())
            .unwrap_or_default();
        match existing {
            Some(it) => {
                editing_item_id.set(Some(it.id));
                item_product.set(None);
                item_fixed_label.set(format!("{} · {}", it.product_code, it.product_name));
                item_group_id.set(it.group_id.to_string());
                item_sort_key.set(it.sort_key);
                item_net.set(it.net);
                item_indicative.set(it.indicative);
                item_price_on_request.set(it.price_on_request);
                item_hidden.set(it.hidden);
                item_desc_fields.set(
                    with_existing_languages(langs, &it.description)
                        .into_iter()
                        .map(|lang| LangFieldDraft {
                            value: RwSignal::new(
                                it.description.get(&lang).cloned().unwrap_or_default(),
                            ),
                            lang,
                        })
                        .collect(),
                );
            }
            None => {
                editing_item_id.set(None);
                item_product.set(None);
                item_fixed_label.set(String::new());
                item_group_id.set(default_gid);
                item_sort_key.set(String::new());
                item_net.set(false);
                item_indicative.set(false);
                item_price_on_request.set(false);
                item_hidden.set(false);
                item_desc_fields.set(
                    langs
                        .into_iter()
                        .map(|lang| LangFieldDraft {
                            lang,
                            value: RwSignal::new(String::new()),
                        })
                        .collect(),
                );
            }
        }
        item_modal_open.set(true);
    });

    let save_item = Callback::new(move |()| {
        let Some(id) = list_id.get_untracked() else {
            return;
        };
        let Ok(gid) = Uuid::parse_str(item_group_id.get_untracked().trim()) else {
            fb.fail("Select a chapter/group first.");
            return;
        };
        let mut description = BTreeMap::new();
        for f in item_desc_fields.get_untracked() {
            let v = f.value.get_untracked().trim().to_string();
            if !v.is_empty() {
                description.insert(f.lang, v);
            }
        }
        let sort_key = item_sort_key.get_untracked().trim().to_string();
        let net = item_net.get_untracked();
        let indicative = item_indicative.get_untracked();
        let price_on_request = item_price_on_request.get_untracked();
        let hidden = item_hidden.get_untracked();

        if let Some(item_id) = editing_item_id.get_untracked() {
            let req = PriceListItemUpdate {
                group_id: gid,
                sort_key,
                price_on_request,
                net,
                indicative,
                hidden,
                description,
            };
            busy.set(true);
            fb.clear();
            spawn_api(
                ctx,
                move |client| async move { client.update_price_list_item(id, item_id, &req).await },
                move |res| {
                    set_alive(busy, false);
                    match res {
                        Ok(_) => {
                            item_modal_open.set(false);
                            fb.ok("Updated price list item.");
                            reload.update(|n| *n += 1);
                        }
                        Err(err) => {
                            fb.fail(err.user_message());
                        }
                    }
                },
            );
        } else {
            let Some(prod) = item_product.get_untracked() else {
                fb.fail("Select a product.");
                return;
            };
            let req = PriceListItemInput {
                product_id: prod.id,
                group_id: gid,
                sort_key,
                price_on_request,
                net,
                indicative,
                hidden,
                description,
            };
            busy.set(true);
            fb.clear();
            spawn_api(
                ctx,
                move |client| async move { client.create_price_list_item(id, &req).await },
                move |res| {
                    set_alive(busy, false);
                    match res {
                        Ok(_) => {
                            item_modal_open.set(false);
                            fb.ok("Added price list item.");
                            reload.update(|n| *n += 1);
                        }
                        Err(err) => {
                            fb.fail(err.user_message());
                        }
                    }
                },
            );
        }
    });

    let confirm_delete_item = Callback::new(move |()| {
        let Some(id) = list_id.get_untracked() else {
            return;
        };
        let Some(it) = delete_item_target.get_untracked() else {
            return;
        };
        busy.set(true);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move { client.delete_price_list_item(id, it.id).await },
            move |res| {
                set_alive(busy, false);
                delete_item_target.set(None);
                match res {
                    Ok(()) => {
                        fb.ok("Removed price list item.");
                        reload.update(|n| *n += 1);
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let save_zones = Callback::new(move |zones: Vec<PriceListZoneInput>| {
        let Some(id) = list_id.get_untracked() else {
            return;
        };
        busy.set(true);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move { client.set_price_list_zones(id, &zones).await },
            move |res| {
                set_alive(busy, false);
                match res {
                    Ok(updated) => {
                        price_list.set(Some(updated));
                        fb.ok("Updated price list zones.");
                        reload.update(|n| *n += 1);
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let open_export_modal = Callback::new(move |existing: Option<PriceListExport>| {
        match existing {
            Some(ex) => {
                editing_export_id.set(Some(ex.id));
                export_code.set(ex.code);
                export_name.set(ex.name);
                export_file_name.set(ex.file_name.unwrap_or_default());
                export_sort_order.set(ex.sort_order.to_string());
                export_group_ids.set(ex.group_ids.into_iter().collect());
            }
            None => {
                editing_export_id.set(None);
                export_code.set(String::new());
                export_name.set(String::new());
                export_file_name.set(String::new());
                let max_sort = exports
                    .get_untracked()
                    .into_iter()
                    .map(|e| e.sort_order)
                    .max()
                    .unwrap_or(0);
                export_sort_order.set((max_sort + 10).to_string());
                export_group_ids.set(HashSet::new());
            }
        }
        export_modal_open.set(true);
    });

    let save_export = Callback::new(move |()| {
        let Some(id) = list_id.get_untracked() else {
            return;
        };
        let code = export_code.get_untracked().trim().to_string();
        let name = export_name.get_untracked().trim().to_string();
        if code.is_empty() || name.is_empty() {
            fb.fail("Export code and name are required.");
            return;
        }
        let req = PriceListExportInput {
            code,
            name,
            file_name: opt_trimmed(&export_file_name.get_untracked()),
            sort_order: export_sort_order
                .get_untracked()
                .trim()
                .parse::<i32>()
                .unwrap_or(10),
            group_ids: export_group_ids.get_untracked().into_iter().collect(),
        };
        let edit_id = editing_export_id.get_untracked();
        busy.set(true);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move {
                match edit_id {
                    Some(eid) => client.update_price_list_export(id, eid, &req).await,
                    None => client.create_price_list_export(id, &req).await,
                }
            },
            move |res| {
                set_alive(busy, false);
                match res {
                    Ok(_) => {
                        export_modal_open.set(false);
                        fb.ok("Saved export profile.");
                        reload.update(|n| *n += 1);
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let confirm_delete_export = Callback::new(move |()| {
        let Some(id) = list_id.get_untracked() else {
            return;
        };
        let Some(ex) = delete_export_target.get_untracked() else {
            return;
        };
        busy.set(true);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move { client.delete_price_list_export(id, ex.id).await },
            move |res| {
                set_alive(busy, false);
                delete_export_target.set(None);
                match res {
                    Ok(()) => {
                        fb.ok("Deleted export profile.");
                        reload.update(|n| *n += 1);
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let run_per_chapter = Callback::new(move |()| {
        let Some(id) = list_id.get_untracked() else {
            return;
        };
        let level = per_chapter_level
            .get_untracked()
            .trim()
            .parse::<i32>()
            .unwrap_or(1)
            .clamp(1, 4);
        busy.set(true);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move {
                client
                    .create_price_list_per_chapter_exports(
                        id,
                        &PerChapterParams { level: Some(level) },
                    )
                    .await
            },
            move |res| {
                set_alive(busy, false);
                per_chapter_open.set(false);
                match res {
                    Ok(created) => {
                        fb.ok(format!("Generated {} export profiles.", created.len()));
                        reload.update(|n| *n += 1);
                    }
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let render_entry = Callback::new(move |entry: ExportPlanEntry| {
        let Some(id) = list_id.get_untracked() else {
            return;
        };
        let filename = entry
            .relative_path
            .rsplit('/')
            .next()
            .unwrap_or("price-list")
            .to_string();
        let mime = entry.format.mime_type();
        busy.set(true);
        fb.clear();
        spawn_api(
            ctx,
            move |client| async move {
                client
                    .render_price_list(
                        id,
                        &RenderPriceListParams {
                            zone_id: Some(entry.zone_id),
                            lang: Some(entry.lang),
                            export_id: entry.export_id,
                            format: Some(entry.format),
                        },
                    )
                    .await
            },
            move |res| {
                set_alive(busy, false);
                match res {
                    Ok(bytes) => match save_file(&filename, mime, &bytes) {
                        Ok(()) => {
                            fb.ok(format!("Downloaded {filename}."));
                        }
                        Err(err) => {
                            fb.fail(err);
                        }
                    },
                    Err(err) => {
                        fb.fail(err.user_message());
                    }
                }
            },
        );
    });

    let product_search = api_picker_search(ctx, |client, query| async move {
        let page = client
            .list_products(&ListProductsParams::new().q(query).active(true).limit(20))
            .await?;
        Ok(page.items)
    });

    let group_footer = ViewFn::from(move || {
        view! {
            <button type="button" class="tc-btn" on:click=move |_| group_modal_open.set(false)>"Cancel"</button>
            <button
                type="button"
                class="tc-btn tc-btn-primary"
                data-target="pl-group-submit"
                disabled=move || busy.get()
                on:click=move |_| save_group.run(())
            >
                "Save group"
            </button>
        }
    });

    let item_footer = ViewFn::from(move || {
        view! {
            <button type="button" class="tc-btn" on:click=move |_| item_modal_open.set(false)>"Cancel"</button>
            <button
                type="button"
                class="tc-btn tc-btn-primary"
                data-target="pl-item-submit"
                disabled=move || busy.get()
                on:click=move |_| save_item.run(())
            >
                "Save item"
            </button>
        }
    });

    let export_footer = ViewFn::from(move || {
        view! {
            <button type="button" class="tc-btn" on:click=move |_| export_modal_open.set(false)>"Cancel"</button>
            <button
                type="button"
                class="tc-btn tc-btn-primary"
                data-target="pl-export-submit"
                disabled=move || busy.get()
                on:click=move |_| save_export.run(())
            >
                "Save profile"
            </button>
        }
    });

    let per_chapter_footer = ViewFn::from(move || {
        view! {
            <button type="button" class="tc-btn" on:click=move |_| per_chapter_open.set(false)>"Cancel"</button>
            <button
                type="button"
                class="tc-btn tc-btn-primary"
                data-target="pl-per-chapter-submit"
                disabled=move || busy.get()
                on:click=move |_| run_per_chapter.run(())
            >
                "Generate"
            </button>
        }
    });

    view! {
        <div data-target="price-list-editor-page" class="tc-stack-md">
            <div class="tc-flex-center">
                <A href=app_href("/price-lists") attr:class="tc-btn tc-btn-ghost tc-btn-sm" attr:data-target="pl-editor-back">
                    "← Price Lists"
                </A>
            </div>

            <FeedbackView fb=fb prefix="pl-editor" dismissible=true />

            {move || match price_list.get() {
                None => view! {
                    <div class="tc-card">
                        <p class="tc-m-0 tc-muted">
                            {if loading.get() { "Loading price list..." } else { "Price list not found or inaccessible." }}
                        </p>
                    </div>
                }.into_any(),
                Some(pl) => {
                    let default_lang = collect_languages(ctx, &pl).into_iter().next().unwrap_or_else(|| "en".to_string());
                    let cur_zones = pl.zones.clone();
                    let company_langs = collect_languages(ctx, &pl);
                    view! {
                        <>
                            <div class="tc-page-header">
                                <div>
                                    <h1 class="tc-page-title">{format!("{} · {}", pl.code, pl.name)}</h1>
                                    <p class="tc-page-subtitle tc-mono">
                                        {format!("Valid from {} · {} items · {} zones", pl.valid_from, pl.item_count, pl.zones.len())}
                                    </p>
                                </div>
                            </div>

                            <SegmentedTabs
                                tabs=editor_segments()
                                active=Signal::derive(move || {
                                    resolve_active_segment(Some(&active_segment.get()), &editor_segments())
                                        .unwrap_or_else(|| "groups".to_string())
                                })
                                on_select=Callback::new(move |seg: String| active_segment.set(seg))
                                target="pl-editor-segments"
                            />

                            {move || match active_segment.get().as_str() {
                                "zones" => {
                                    let assigned_ids: HashSet<Uuid> = cur_zones.iter().map(|z| z.price_zone_id).collect();
                                    let free_zones: Vec<PriceZone> = all_zones
                                        .get()
                                        .into_iter()
                                        .filter(|z| !assigned_ids.contains(&z.id))
                                        .collect();
                                    view! {
                                        <div class="tc-card tc-stack-md" data-target="pl-zones-panel">
                                            <div class="tc-page-header tc-mb-0">
                                                <h2 class="tc-m-0 tc-fs-16">"Assigned Price Zones & Languages"</h2>
                                            </div>
                                            {if cur_zones.is_empty() {
                                                view! { <p class="tc-m-0 tc-muted">"No price zones assigned yet."</p> }.into_any()
                                            } else {
                                                let total_z = cur_zones.len();
                                                view! {
                                                    <div class="tc-stack-sm">
                                                        {cur_zones.iter().enumerate().map(|(idx, z)| {
                                                            let z_code = z.price_zone_code.clone();
                                                            let z_name = z.price_zone_name.clone();
                                                            let z_langs = z.languages.clone();
                                                            let mut lang_pool = company_langs.clone();
                                                            for l in &z_langs {
                                                                if !lang_pool.contains(l) {
                                                                    lang_pool.push(l.clone());
                                                                }
                                                            }
                                                            let zones_for_toggle = cur_zones.clone();
                                                            let zones_sv = StoredValue::new(cur_zones.clone());
                                                            let is_first = idx == 0;
                                                            let is_last = idx + 1 >= total_z;
                                                            view! {
                                                                <div class="tc-card" style="padding: var(--space-sm) var(--space-md); display: flex; align-items: center; justify-content: space-between; gap: var(--space-sm); flex-wrap: wrap;" data-target=format!("pl-zone-row-{z_code}")>
                                                                    <div>
                                                                        <strong class="tc-mono">{z_code.clone()}</strong>
                                                                        " · "
                                                                        <span>{z_name}</span>
                                                                    </div>
                                                                    <div style="display: flex; align-items: center; gap: var(--space-xs); flex-wrap: wrap;">
                                                                        {lang_pool.into_iter().map(|lc| {
                                                                            let active = z_langs.contains(&lc);
                                                                            let list_snap = zones_for_toggle.clone();
                                                                            let lc_click = lc.clone();
                                                                            let only_one = z_langs.len() == 1 && active;
                                                                            view! {
                                                                                <button
                                                                                    type="button"
                                                                                    class=if active { "tc-btn tc-btn-sm tc-btn-primary" } else { "tc-btn tc-btn-sm" }
                                                                                    disabled=move || !can_write.get() || busy.get() || only_one
                                                                                    on:click=move |_| {
                                                                                        let mut body: Vec<PriceListZoneInput> = list_snap.iter().map(|x| PriceListZoneInput {
                                                                                            price_zone_id: x.price_zone_id,
                                                                                            languages: x.languages.clone(),
                                                                                        }).collect();
                                                                                        if active {
                                                                                            body[idx].languages.retain(|c| c != &lc_click);
                                                                                        } else {
                                                                                            body[idx].languages.push(lc_click.clone());
                                                                                        }
                                                                                        save_zones.run(body);
                                                                                    }
                                                                                >
                                                                                    {lc.to_ascii_uppercase()}
                                                                                </button>
                                                                            }
                                                                        }).collect_view()}
                                                                        <Show when=move || can_write.get()>
                                                                            <button
                                                                                type="button"
                                                                                class="tc-btn tc-btn-sm tc-btn-ghost"
                                                                                disabled=move || busy.get() || is_first
                                                                                on:click=move |_| {
                                                                                    let mut body: Vec<PriceListZoneInput> = zones_sv.with_value(|zv| {
                                                                                        zv.iter().map(|x| PriceListZoneInput {
                                                                                            price_zone_id: x.price_zone_id,
                                                                                            languages: x.languages.clone(),
                                                                                        }).collect()
                                                                                    });
                                                                                    if idx > 0 {
                                                                                        body.swap(idx, idx - 1);
                                                                                        save_zones.run(body);
                                                                                    }
                                                                                }
                                                                            >
                                                                                "↑"
                                                                            </button>
                                                                            <button
                                                                                type="button"
                                                                                class="tc-btn tc-btn-sm tc-btn-ghost"
                                                                                disabled=move || busy.get() || is_last
                                                                                on:click=move |_| {
                                                                                    let mut body: Vec<PriceListZoneInput> = zones_sv.with_value(|zv| {
                                                                                        zv.iter().map(|x| PriceListZoneInput {
                                                                                            price_zone_id: x.price_zone_id,
                                                                                            languages: x.languages.clone(),
                                                                                        }).collect()
                                                                                    });
                                                                                    if idx + 1 < body.len() {
                                                                                        body.swap(idx, idx + 1);
                                                                                        save_zones.run(body);
                                                                                    }
                                                                                }
                                                                            >
                                                                                "↓"
                                                                            </button>
                                                                            <button
                                                                                type="button"
                                                                                class="tc-btn tc-btn-sm tc-btn-danger"
                                                                                disabled=move || busy.get()
                                                                                on:click=move |_| {
                                                                                    let mut body: Vec<PriceListZoneInput> = zones_sv.with_value(|zv| {
                                                                                        zv.iter().map(|x| PriceListZoneInput {
                                                                                            price_zone_id: x.price_zone_id,
                                                                                            languages: x.languages.clone(),
                                                                                        }).collect()
                                                                                    });
                                                                                    body.remove(idx);
                                                                                    save_zones.run(body);
                                                                                }
                                                                            >
                                                                                "Remove"
                                                                            </button>
                                                                        </Show>
                                                                    </div>
                                                                </div>
                                                            }
                                                        }).collect_view()}
                                                    </div>
                                                }.into_any()
                                            }}

                                            {(!free_zones.is_empty()).then(|| {
                                                let zones_for_add = StoredValue::new(cur_zones.clone());
                                                let langs_default = StoredValue::new(
                                                    company_langs
                                                        .first()
                                                        .cloned()
                                                        .map(|l| vec![l])
                                                        .unwrap_or_else(|| vec!["en".to_string()]),
                                                );
                                                let free_sv = StoredValue::new(free_zones);
                                                view! {
                                                    <Show when=move || can_write.get()>
                                                        <div class="tc-row">
                                                            <select
                                                                class="tc-select tc-maxw-240"
                                                                data-target="pl-zone-pick"
                                                                prop:value=move || add_zone_id.get()
                                                                on:change=move |ev| add_zone_id.set(event_target_value(&ev))
                                                            >
                                                                <option value="">"Select price zone to add..."</option>
                                                                {free_sv.with_value(|fz| fz.iter().map(|z| {
                                                                    let id_s = z.id.to_string();
                                                                    view! { <option value=id_s>{format!("{} · {}", z.code, z.name)}</option> }
                                                                }).collect_view())}
                                                            </select>
                                                            <button
                                                                type="button"
                                                                class="tc-btn tc-btn-primary tc-btn-sm"
                                                                data-target="pl-zone-add"
                                                                disabled=move || busy.get() || add_zone_id.get().trim().is_empty()
                                                                on:click=move |_| {
                                                                    let Ok(zid) = Uuid::parse_str(add_zone_id.get_untracked().trim()) else {
                                                                        return;
                                                                    };
                                                                    let mut body: Vec<PriceListZoneInput> = zones_for_add.with_value(|cz| {
                                                                        cz.iter().map(|x| PriceListZoneInput {
                                                                            price_zone_id: x.price_zone_id,
                                                                            languages: x.languages.clone(),
                                                                        }).collect()
                                                                    });
                                                                    let init_langs = zones_for_add.with_value(|cz| {
                                                                        cz.first()
                                                                            .map(|f| f.languages.clone())
                                                                            .unwrap_or_else(|| langs_default.get_value())
                                                                    });
                                                                    body.push(PriceListZoneInput {
                                                                        price_zone_id: zid,
                                                                        languages: init_langs,
                                                                    });
                                                                    add_zone_id.set(String::new());
                                                                    save_zones.run(body);
                                                                }
                                                            >
                                                                "+ Add zone"
                                                            </button>
                                                        </div>
                                                    </Show>
                                                }
                                            })}
                                        </div>
                                    }.into_any()
                                }
                                "exports" => view! {
                                    <div class="tc-stack-md" data-target="pl-exports-panel">
                                        <div class="tc-card">
                                            <div class="tc-page-header tc-mb-sm">
                                                <h2 class="tc-m-0 tc-fs-16">"Export Profiles"</h2>
                                                <Show when=move || can_write.get()>
                                                    <div class="tc-header-actions">
                                                        <button
                                                            type="button"
                                                            class="tc-btn tc-btn-sm"
                                                            data-target="pl-per-chapter-btn"
                                                            on:click=move |_| per_chapter_open.set(true)
                                                        >
                                                            "Generate per chapter"
                                                        </button>
                                                        <button
                                                            type="button"
                                                            class="tc-btn tc-btn-primary tc-btn-sm"
                                                            data-target="pl-export-add"
                                                            on:click=move |_| open_export_modal.run(None)
                                                        >
                                                            "+ Add profile"
                                                        </button>
                                                    </div>
                                                </Show>
                                            </div>
                                            <div class="tc-table-wrap">
                                                <table class="tc-table">
                                                    <thead>
                                                        <tr>
                                                            <th>"Code"</th>
                                                            <th>"Name"</th>
                                                            <th>"File template"</th>
                                                            <th class="tc-num">"Order"</th>
                                                            <th class="tc-num">"Groups"</th>
                                                            <Show when=move || can_write.get()><th>"Actions"</th></Show>
                                                        </tr>
                                                    </thead>
                                                    <tbody>
                                                        {move || {
                                                            let list = exports.get();
                                                            if list.is_empty() {
                                                                return view! {
                                                                    <tr><td colspan="6" class="tc-muted">"No export profiles configured (renders whole list)."</td></tr>
                                                                }.into_any();
                                                            }
                                                            list.into_iter().map(|ex| {
                                                                let ex_id = ex.id;
                                                                let ex_edit = StoredValue::new(ex.clone());
                                                                let ex_del = StoredValue::new(ex.clone());
                                                                view! {
                                                                    <tr data-target=format!("pl-export-row-{ex_id}")>
                                                                        <td class="tc-mono">{ex.code}</td>
                                                                        <td>{ex.name}</td>
                                                                        <td class="tc-mono">{ex.file_name.unwrap_or_else(|| "—".to_string())}</td>
                                                                        <td class="tc-num">{ex.sort_order}</td>
                                                                        <td class="tc-num">{if ex.group_ids.is_empty() { "All".to_string() } else { ex.group_ids.len().to_string() }}</td>
                                                                        <Show when=move || can_write.get()>
                                                                            <td>
                                                                                <div class="tc-flex-gap-xs">
                                                                                    <button
                                                                                        type="button"
                                                                                        class="tc-btn tc-btn-sm"
                                                                                        on:click=move |_| open_export_modal.run(Some(ex_edit.get_value()))
                                                                                    >
                                                                                        "Edit"
                                                                                    </button>
                                                                                    <button
                                                                                        type="button"
                                                                                        class="tc-btn tc-btn-sm tc-btn-danger"
                                                                                        on:click=move |_| delete_export_target.set(Some(ex_del.get_value()))
                                                                                    >
                                                                                        "Delete"
                                                                                    </button>
                                                                                </div>
                                                                            </td>
                                                                        </Show>
                                                                    </tr>
                                                                }
                                                            }).collect_view().into_any()
                                                        }}
                                                    </tbody>
                                                </table>
                                            </div>
                                        </div>

                                        <div class="tc-card" data-target="pl-export-plan-card">
                                            <div class="tc-page-header tc-mb-sm">
                                                <h2 class="tc-m-0 tc-fs-16">"Export Plan & Render"</h2>
                                                <div class="tc-header-actions">
                                                    <select
                                                        class="tc-select"
                                                        style="max-width: 140px;"
                                                        data-target="pl-render-format"
                                                        prop:value=move || plan_format.get().as_str().to_string()
                                                        on:change=move |ev| {
                                                            let v = event_target_value(&ev);
                                                            plan_format.set(if v == "xlsx" { RenderFormat::Xlsx } else { RenderFormat::Pdf });
                                                        }
                                                    >
                                                        <option value="pdf">"PDF"</option>
                                                        <option value="xlsx">"Excel (.xlsx)"</option>
                                                    </select>
                                                    <button
                                                        type="button"
                                                        class="tc-btn tc-btn-sm"
                                                        data-target="pl-plan-refresh"
                                                        on:click=move |_| reload.update(|n| *n += 1)
                                                    >
                                                        "Refresh plan"
                                                    </button>
                                                </div>
                                            </div>
                                            <div class="tc-table-wrap">
                                                <table class="tc-table">
                                                    <thead>
                                                        <tr>
                                                            <th>"Zone"</th>
                                                            <th>"Language"</th>
                                                            <th>"Format"</th>
                                                            <th>"Path"</th>
                                                            <th>"Action"</th>
                                                        </tr>
                                                    </thead>
                                                    <tbody>
                                                        {move || {
                                                            let list = plan.get();
                                                            if list.is_empty() {
                                                                return view! {
                                                                    <tr><td colspan="5" class="tc-muted">"Assign at least one zone to generate an export plan."</td></tr>
                                                                }.into_any();
                                                            }
                                                            list.into_iter().map(|entry| {
                                                                let entry_clone = entry.clone();
                                                                view! {
                                                                    <tr>
                                                                        <td class="tc-mono">{entry.zone_code}</td>
                                                                        <td class="tc-mono">{entry.lang.to_ascii_uppercase()}</td>
                                                                        <td><span class="tc-badge">{entry.format.as_str()}</span></td>
                                                                        <td class="tc-mono">{entry.relative_path}</td>
                                                                        <td>
                                                                            <button
                                                                                type="button"
                                                                                class="tc-btn tc-btn-primary tc-btn-sm"
                                                                                disabled=move || busy.get()
                                                                                on:click=move |_| render_entry.run(entry_clone.clone())
                                                                            >
                                                                                "Render"
                                                                            </button>
                                                                        </td>
                                                                    </tr>
                                                                }
                                                            }).collect_view().into_any()
                                                        }}
                                                    </tbody>
                                                </table>
                                            </div>
                                        </div>
                                    </div>
                                }.into_any(),
                                _ => {
                                    let def_lang_items = default_lang.clone();
                                    let def_lang_groups = default_lang.clone();
                                    view! {
                                        <div class="tc-stack-md">
                                            <div class="tc-card" data-target="pl-groups-card">
                                                <div class="tc-page-header tc-mb-sm">
                                                    <h2 class="tc-m-0 tc-fs-16">"Chapters & Groups"</h2>
                                                    <Show when=move || can_write.get()>
                                                        <button
                                                            type="button"
                                                            class="tc-btn tc-btn-primary tc-btn-sm"
                                                            data-target="pl-group-add"
                                                            on:click=move |_| open_group_modal.run((None, None))
                                                        >
                                                            "+ Add chapter"
                                                        </button>
                                                    </Show>
                                                </div>
                                                <div class="tc-table-wrap">
                                                    <table class="tc-table">
                                                        <thead>
                                                            <tr>
                                                                <th>"Title"</th>
                                                                <th class="tc-num">"Order"</th>
                                                                <th>"Options"</th>
                                                                <Show when=move || can_write.get()><th>"Actions"</th></Show>
                                                            </tr>
                                                        </thead>
                                                        <tbody>
                                                            {move || {
                                                                let tree = flatten_groups(&groups.get());
                                                                if tree.is_empty() {
                                                                    return view! {
                                                                        <tr><td colspan="4" class="tc-muted">"No chapters yet."</td></tr>
                                                                    }.into_any();
                                                                }
                                                                tree.into_iter().map(|node| {
                                                                    let g = node.group;
                                                                    let gid = g.id;
                                                                    let title = pick_label(&g.title, &def_lang_groups);
                                                                    let pad = format!("padding-left: {}px;", node.depth * 20);
                                                                    let g_child = gid;
                                                                    let g_edit = StoredValue::new(g.clone());
                                                                    let g_del = StoredValue::new(g.clone());
                                                                    view! {
                                                                        <tr data-target=format!("pl-group-row-{gid}")>
                                                                            <td><span style=pad>{title}</span></td>
                                                                            <td class="tc-num">{g.sort_order}</td>
                                                                            <td>
                                                                                <div style="display: flex; gap: 4px; flex-wrap: wrap;">
                                                                                    {g.page_break.then(|| view! { <span class="tc-badge">"Page break"</span> })}
                                                                                    {(!g.show_title).then(|| view! { <span class="tc-badge">"Hidden title"</span> })}
                                                                                    {(!g.gap_mm.is_zero()).then(|| view! { <span class="tc-badge">{format!("{}mm", g.gap_mm)}</span> })}
                                                                                </div>
                                                                            </td>
                                                                            <Show when=move || can_write.get()>
                                                                                <td>
                                                                                    <div class="tc-flex-gap-xs">
                                                                                        <button
                                                                                            type="button"
                                                                                            class="tc-btn tc-btn-sm tc-btn-ghost"
                                                                                            on:click=move |_| open_group_modal.run((None, Some(g_child)))
                                                                                        >
                                                                                            "+ Child"
                                                                                        </button>
                                                                                        <button
                                                                                            type="button"
                                                                                            class="tc-btn tc-btn-sm"
                                                                                            on:click=move |_| open_group_modal.run((Some(g_edit.get_value()), None))
                                                                                        >
                                                                                            "Edit"
                                                                                        </button>
                                                                                        <button
                                                                                            type="button"
                                                                                            class="tc-btn tc-btn-sm tc-btn-danger"
                                                                                            on:click=move |_| delete_group_target.set(Some(g_del.get_value()))
                                                                                        >
                                                                                            "Delete"
                                                                                        </button>
                                                                                    </div>
                                                                                </td>
                                                                            </Show>
                                                                        </tr>
                                                                    }
                                                                }).collect_view().into_any()
                                                            }}
                                                        </tbody>
                                                    </table>
                                                </div>
                                            </div>

                                            <div class="tc-card" data-target="pl-items-card">
                                                <div class="tc-page-header tc-mb-sm">
                                                    <h2 class="tc-m-0 tc-fs-16">"Line Items"</h2>
                                                    <Show when=move || can_write.get()>
                                                        <button
                                                            type="button"
                                                            class="tc-btn tc-btn-primary tc-btn-sm"
                                                            data-target="pl-item-add"
                                                            disabled=move || groups.with(Vec::is_empty)
                                                            on:click=move |_| open_item_modal.run(None)
                                                        >
                                                            "+ Add item"
                                                        </button>
                                                    </Show>
                                                </div>
                                                <div class="tc-table-wrap">
                                                    <table class="tc-table">
                                                        <thead>
                                                            <tr>
                                                                <th>"Sort"</th>
                                                                <th>"Product"</th>
                                                                <th>"Group"</th>
                                                                <th>"Flags"</th>
                                                                <Show when=move || can_write.get()><th>"Actions"</th></Show>
                                                            </tr>
                                                        </thead>
                                                        <tbody>
                                                            {move || {
                                                                let g_map: BTreeMap<Uuid, String> = groups
                                                                    .get()
                                                                    .into_iter()
                                                                    .map(|g| (g.id, pick_label(&g.title, &def_lang_items)))
                                                                    .collect();
                                                                let list = items.get();
                                                                if list.is_empty() {
                                                                    return view! {
                                                                        <tr><td colspan="5" class="tc-muted">"No items in this price list."</td></tr>
                                                                    }.into_any();
                                                                }
                                                                list.into_iter().map(|it| {
                                                                    let iid = it.id;
                                                                    let g_name = g_map.get(&it.group_id).cloned().unwrap_or_else(|| it.group_id.to_string());
                                                                    let it_edit = StoredValue::new(it.clone());
                                                                    let it_del = StoredValue::new(it.clone());
                                                                    view! {
                                                                        <tr data-target=format!("pl-item-row-{iid}")>
                                                                            <td class="tc-mono">{it.sort_key}</td>
                                                                            <td>
                                                                                <span class="tc-mono">{it.product_code}</span>
                                                                                " · "
                                                                                {it.product_name}
                                                                            </td>
                                                                            <td>{g_name}</td>
                                                                            <td>
                                                                                <div style="display: flex; gap: 4px; flex-wrap: wrap;">
                                                                                    {it.net.then(|| view! { <span class="tc-badge">"Net"</span> })}
                                                                                    {it.indicative.then(|| view! { <span class="tc-badge tc-badge-warning">"Indicative"</span> })}
                                                                                    {it.price_on_request.then(|| view! { <span class="tc-badge">"PoR"</span> })}
                                                                                    {it.hidden.then(|| view! { <span class="tc-badge tc-badge-error">"Hidden"</span> })}
                                                                                </div>
                                                                            </td>
                                                                            <Show when=move || can_write.get()>
                                                                                <td>
                                                                                    <div class="tc-flex-gap-xs">
                                                                                        <button
                                                                                            type="button"
                                                                                            class="tc-btn tc-btn-sm"
                                                                                            on:click=move |_| open_item_modal.run(Some(it_edit.get_value()))
                                                                                        >
                                                                                            "Edit"
                                                                                        </button>
                                                                                        <button
                                                                                            type="button"
                                                                                            class="tc-btn tc-btn-sm tc-btn-danger"
                                                                                            on:click=move |_| delete_item_target.set(Some(it_del.get_value()))
                                                                                        >
                                                                                            "Delete"
                                                                                        </button>
                                                                                    </div>
                                                                                </td>
                                                                            </Show>
                                                                        </tr>
                                                                    }
                                                                }).collect_view().into_any()
                                                            }}
                                                        </tbody>
                                                    </table>
                                                </div>
                                            </div>
                                        </div>
                                    }.into_any()
                                }
                            }}
                        </>
                    }.into_any()
                }
            }}

            <Modal
                open=group_modal_open
                title=Signal::derive(move || {
                    if editing_group_id.get().is_some() { "Edit group".to_string() } else { "New group / chapter".to_string() }
                })
                target="pl-group-modal"
                on_close=Callback::new(move |()| group_modal_open.set(false))
                footer=group_footer
            >
                <div class="tc-form-grid">
                    <div class="tc-field tc-form-span-2">
                        <label class="tc-label" for="pl-grp-parent">"Parent group"</label>
                        <select
                            id="pl-grp-parent"
                            data-target="pl-group-parent"
                            class="tc-select"
                            prop:value=move || group_parent_id.get()
                            on:change=move |ev| group_parent_id.set(event_target_value(&ev))
                        >
                            <option value="">"— Top-level chapter —"</option>
                            {move || flatten_groups(&groups.get()).into_iter().filter(|n| Some(n.group.id) != editing_group_id.get()).map(|n| {
                                let id_s = n.group.id.to_string();
                                let indent = "  ".repeat(n.depth);
                                let lbl = pick_label(&n.group.title, "en");
                                view! { <option value=id_s>{format!("{indent}{lbl}")}</option> }
                            }).collect_view()}
                        </select>
                    </div>
                    <div class="tc-field">
                        <label class="tc-label" for="pl-grp-sort">"Sort order"</label>
                        <input
                            id="pl-grp-sort"
                            data-target="pl-group-sort"
                            class="tc-input tc-num"
                            type="text"
                            prop:value=move || group_sort_order.get()
                            on:input=move |ev| group_sort_order.set(event_target_value(&ev))
                        />
                    </div>
                    <DecimalInput value=group_gap_mm scale=2 label="Gap (mm)" target="pl-group-gap" />
                    <div class="tc-field">
                        <label class="tc-checkbox-row">
                            <input
                                type="checkbox"
                                data-target="pl-group-page-break"
                                prop:checked=move || group_page_break.get()
                                on:change=move |ev| group_page_break.set(event_target_checked(&ev))
                            />
                            <span>"Start on new page"</span>
                        </label>
                    </div>
                    <div class="tc-field">
                        <label class="tc-checkbox-row">
                            <input
                                type="checkbox"
                                data-target="pl-group-show-title"
                                prop:checked=move || group_show_title.get()
                                on:change=move |ev| group_show_title.set(event_target_checked(&ev))
                            />
                            <span>"Print title"</span>
                        </label>
                    </div>
                    {move || group_title_fields.get().into_iter().map(|f| {
                        let lbl = format!("Title ({})", f.lang.to_ascii_uppercase());
                        let tgt = format!("pl-group-title-{}", f.lang);
                        let val_sig = f.value;
                        view! {
                            <div class="tc-field tc-form-span-2">
                                <label class="tc-label">{lbl}</label>
                                <input
                                    data-target=tgt
                                    class="tc-input"
                                    type="text"
                                    prop:value=move || val_sig.get()
                                    on:input=move |ev| val_sig.set(event_target_value(&ev))
                                />
                            </div>
                        }
                    }).collect_view()}
                </div>
            </Modal>

            <ConfirmDialog
                open=Signal::derive(move || delete_group_target.get().is_some())
                title="Delete group"
                message="Delete this group and its nested subgroups/items?"
                confirm_label="Delete"
                destructive=true
                busy=busy
                target="pl-group-delete-confirm"
                on_confirm=confirm_delete_group
                on_cancel=Callback::new(move |()| delete_group_target.set(None))
            />

            <Modal
                open=item_modal_open
                title=Signal::derive(move || {
                    if editing_item_id.get().is_some() { "Edit price list item".to_string() } else { "Add product to price list".to_string() }
                })
                target="pl-item-modal"
                on_close=Callback::new(move |()| item_modal_open.set(false))
                footer=item_footer
            >
                <div class="tc-form-grid">
                    {move || match editing_item_id.get() {
                        Some(_) => view! {
                            <div class="tc-field tc-form-span-2">
                                <span class="tc-label">"Product"</span>
                                <strong>{move || item_fixed_label.get()}</strong>
                            </div>
                        }.into_any(),
                        None => view! {
                            <div class="tc-field tc-form-span-2">
                                <SearchPicker<Product>
                                    search=product_search
                                    selected=item_product
                                    display=Callback::new(|p: Product| format!("{} · {}", p.code, p.name))
                                    label="Product *"
                                    target="pl-item-product"
                                />
                            </div>
                        }.into_any(),
                    }}
                    <div class="tc-field">
                        <label class="tc-label" for="pl-it-grp">"Group *"</label>
                        <select
                            id="pl-it-grp"
                            data-target="pl-item-group"
                            class="tc-select"
                            prop:value=move || item_group_id.get()
                            on:change=move |ev| item_group_id.set(event_target_value(&ev))
                        >
                            {move || flatten_groups(&groups.get()).into_iter().map(|n| {
                                let id_s = n.group.id.to_string();
                                let indent = "  ".repeat(n.depth);
                                let lbl = pick_label(&n.group.title, "en");
                                view! { <option value=id_s>{format!("{indent}{lbl}")}</option> }
                            }).collect_view()}
                        </select>
                    </div>
                    <div class="tc-field">
                        <label class="tc-label" for="pl-it-sort">"Sort key (e.g. 10.2)"</label>
                        <input
                            id="pl-it-sort"
                            data-target="pl-item-sort-key"
                            class="tc-input"
                            type="text"
                            prop:value=move || item_sort_key.get()
                            on:input=move |ev| item_sort_key.set(event_target_value(&ev))
                        />
                    </div>
                    <div class="tc-field">
                        <label class="tc-checkbox-row">
                            <input type="checkbox" data-target="pl-item-net" prop:checked=move || item_net.get() on:change=move |ev| item_net.set(event_target_checked(&ev)) />
                            <span>"Net price"</span>
                        </label>
                    </div>
                    <div class="tc-field">
                        <label class="tc-checkbox-row">
                            <input type="checkbox" data-target="pl-item-indicative" prop:checked=move || item_indicative.get() on:change=move |ev| item_indicative.set(event_target_checked(&ev)) />
                            <span>"Indicative price"</span>
                        </label>
                    </div>
                    <div class="tc-field">
                        <label class="tc-checkbox-row">
                            <input type="checkbox" data-target="pl-item-por" prop:checked=move || item_price_on_request.get() on:change=move |ev| item_price_on_request.set(event_target_checked(&ev)) />
                            <span>"Price on request"</span>
                        </label>
                    </div>
                    <div class="tc-field">
                        <label class="tc-checkbox-row">
                            <input type="checkbox" data-target="pl-item-hidden" prop:checked=move || item_hidden.get() on:change=move |ev| item_hidden.set(event_target_checked(&ev)) />
                            <span>"Hidden"</span>
                        </label>
                    </div>
                    {move || item_desc_fields.get().into_iter().map(|f| {
                        let lbl = format!("Override description ({})", f.lang.to_ascii_uppercase());
                        let tgt = format!("pl-item-desc-{}", f.lang);
                        let val_sig = f.value;
                        view! {
                            <div class="tc-field tc-form-span-2">
                                <label class="tc-label">{lbl}</label>
                                <input
                                    data-target=tgt
                                    class="tc-input"
                                    type="text"
                                    prop:value=move || val_sig.get()
                                    on:input=move |ev| val_sig.set(event_target_value(&ev))
                                />
                            </div>
                        }
                    }).collect_view()}
                </div>
            </Modal>

            <ConfirmDialog
                open=Signal::derive(move || delete_item_target.get().is_some())
                title="Remove item"
                message="Remove this product from the price list?"
                confirm_label="Remove"
                destructive=true
                busy=busy
                target="pl-item-delete-confirm"
                on_confirm=confirm_delete_item
                on_cancel=Callback::new(move |()| delete_item_target.set(None))
            />

            <Modal
                open=export_modal_open
                title=Signal::derive(move || {
                    if editing_export_id.get().is_some() { "Edit export profile".to_string() } else { "New export profile".to_string() }
                })
                target="pl-export-modal"
                on_close=Callback::new(move |()| export_modal_open.set(false))
                footer=export_footer
            >
                <div class="tc-form-grid">
                    <div class="tc-field">
                        <label class="tc-label" for="pl-exp-code">"Code *"</label>
                        <input
                            id="pl-exp-code"
                            data-target="pl-export-code"
                            class="tc-input"
                            type="text"
                            prop:value=move || export_code.get()
                            on:input=move |ev| export_code.set(event_target_value(&ev))
                        />
                    </div>
                    <div class="tc-field">
                        <label class="tc-label" for="pl-exp-sort">"Sort order"</label>
                        <input
                            id="pl-exp-sort"
                            data-target="pl-export-sort"
                            class="tc-input tc-num"
                            type="text"
                            prop:value=move || export_sort_order.get()
                            on:input=move |ev| export_sort_order.set(event_target_value(&ev))
                        />
                    </div>
                    <div class="tc-field tc-form-span-2">
                        <label class="tc-label" for="pl-exp-name">"Name *"</label>
                        <input
                            id="pl-exp-name"
                            data-target="pl-export-name"
                            class="tc-input"
                            type="text"
                            prop:value=move || export_name.get()
                            on:input=move |ev| export_name.set(event_target_value(&ev))
                        />
                    </div>
                    <div class="tc-field tc-form-span-2">
                        <label class="tc-label" for="pl-exp-fn">"File name template (optional)"</label>
                        <input
                            id="pl-exp-fn"
                            data-target="pl-export-filename"
                            class="tc-input"
                            type="text"
                            placeholder="{list}_{zone}_{lang}_{code}"
                            prop:value=move || export_file_name.get()
                            on:input=move |ev| export_file_name.set(event_target_value(&ev))
                        />
                    </div>
                    <div class="tc-field tc-form-span-2">
                        <span class="tc-label">"Chapters (leave empty for whole list)"</span>
                        <div class="tc-checkbox-grid">
                            {move || flatten_groups(&groups.get()).into_iter().map(|n| {
                                let gid = n.group.id;
                                let lbl = pick_label(&n.group.title, "en");
                                view! {
                                    <label class="tc-checkbox-row">
                                        <input
                                            type="checkbox"
                                            prop:checked=move || export_group_ids.with(|s| s.contains(&gid))
                                            on:change=move |ev| {
                                                let on = event_target_checked(&ev);
                                                export_group_ids.update(|s| {
                                                    if on {
                                                        s.insert(gid);
                                                    } else {
                                                        s.remove(&gid);
                                                    }
                                                });
                                            }
                                        />
                                        <span>{lbl}</span>
                                    </label>
                                }
                            }).collect_view()}
                        </div>
                    </div>
                </div>
            </Modal>

            <ConfirmDialog
                open=Signal::derive(move || delete_export_target.get().is_some())
                title="Delete export profile"
                message="Delete this export profile?"
                confirm_label="Delete"
                destructive=true
                busy=busy
                target="pl-export-delete-confirm"
                on_confirm=confirm_delete_export
                on_cancel=Callback::new(move |()| delete_export_target.set(None))
            />

            <Modal
                open=per_chapter_open
                title="Generate exports per chapter"
                target="pl-per-chapter-modal"
                on_close=Callback::new(move |()| per_chapter_open.set(false))
                footer=per_chapter_footer
            >
                <div class="tc-field">
                    <label class="tc-label" for="pl-pc-level">"Group depth level (1 = chapters)"</label>
                    <input
                        id="pl-pc-level"
                        data-target="pl-per-chapter-level"
                        class="tc-input tc-num"
                        type="text"
                        prop:value=move || per_chapter_level.get()
                        on:input=move |ev| per_chapter_level.set(event_target_value(&ev))
                    />
                </div>
            </Modal>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn existing_texts_keep_their_language_field() {
        let langs = vec!["nl".to_string(), "fr".to_string()];
        let existing = BTreeMap::from([
            ("de".to_string(), "Pumpen".to_string()),
            ("nl".to_string(), "Pompen".to_string()),
        ]);
        assert_eq!(
            with_existing_languages(langs.clone(), &existing),
            ["nl", "fr", "de"]
        );
        assert_eq!(
            with_existing_languages(langs, &BTreeMap::new()),
            ["nl", "fr"]
        );
    }
}
