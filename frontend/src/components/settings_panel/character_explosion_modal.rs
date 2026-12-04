use crate::components::common::modal::ModalShell;
use crate::components::ai::polish_button::PolishButton;
use crate::state::AppContext;
use crate::tauri_api::invoke_cmd;
use leptos::prelude::*;
use shared_types::{
    Character, CharacterAppearance, CharacterAssetItem, CharacterCore, CharacterSecret,
    CharacterVoice, ExplodedProfile,
};

#[component]
pub fn CharacterExplosionModal(
    app_ctx: AppContext,
    character: RwSignal<Option<Character>>,
    on_saved: Callback<()>,
) -> impl IntoView {
    // Extracted 6-dimension state
    let core_desire = RwSignal::new(String::new());
    let core_need = RwSignal::new(String::new());
    let core_flaw = RwSignal::new(String::new());
    let core_principle = RwSignal::new(String::new());

    let app_features = RwSignal::new(String::new());
    let app_clothing = RwSignal::new(String::new());
    let app_gestures = RwSignal::new(String::new());

    let voice_tone = RwSignal::new(String::new());
    let voice_catchphrase = RwSignal::new(String::new());
    let voice_triggers = RwSignal::new(String::new());

    let sec_identity = RwSignal::new(String::new());
    let sec_weakness = RwSignal::new(String::new());
    let sec_secret = RwSignal::new(String::new());

    let faction = RwSignal::new("默认阵营".to_string());
    let importance = RwSignal::new(2i32);
    let assets = RwSignal::new(Vec::<CharacterAssetItem>::new());
    let raw_notes = RwSignal::new(String::new());

    let active_dimension = RwSignal::new("core".to_string()); // "core" | "appearance" | "voice" | "assets" | "secret"

    // Sync when modal opens
    Effect::new(move |_| {
        if let Some(ch) = character.get() {
            let ep = ExplodedProfile::parse_from_str(&ch.profile);
            core_desire.set(ep.core.desire);
            core_need.set(ep.core.inner_need);
            core_flaw.set(ep.core.flaw);
            core_principle.set(ep.core.principle);

            app_features.set(ep.appearance.features);
            app_clothing.set(ep.appearance.clothing);
            app_gestures.set(ep.appearance.gestures);

            voice_tone.set(ep.voice.tone);
            voice_catchphrase.set(ep.voice.catchphrase);
            voice_triggers.set(ep.voice.triggers);

            sec_identity.set(ep.secret.identity);
            sec_weakness.set(ep.secret.weakness);
            sec_secret.set(ep.secret.secret);

            faction.set(if ep.faction.is_empty() {
                "默认阵营".to_string()
            } else {
                ep.faction
            });
            importance.set(if ep.importance == 0 { 2 } else { ep.importance });
            assets.set(ep.assets);
            raw_notes.set(ep.raw_notes);
        }
    });

    let on_save = move |_| {
        if let (Some(ch), Some(novel)) = (character.get(), app_ctx.current_novel.get()) {
            let ep = ExplodedProfile {
                core: CharacterCore {
                    desire: core_desire.get(),
                    inner_need: core_need.get(),
                    flaw: core_flaw.get(),
                    principle: core_principle.get(),
                },
                appearance: CharacterAppearance {
                    features: app_features.get(),
                    clothing: app_clothing.get(),
                    gestures: app_gestures.get(),
                },
                voice: CharacterVoice {
                    tone: voice_tone.get(),
                    catchphrase: voice_catchphrase.get(),
                    triggers: voice_triggers.get(),
                },
                assets: assets.get(),
                secret: CharacterSecret {
                    identity: sec_identity.get(),
                    weakness: sec_weakness.get(),
                    secret: sec_secret.get(),
                },
                faction: faction.get(),
                importance: importance.get(),
                raw_notes: raw_notes.get(),
            };

            let json_str = ep.to_json_string();
            let cid = ch.id.clone();
            let cname = ch.name.clone();
            let caliases = ch.aliases.clone();
            let nid = novel.id;

            leptos::task::spawn_local(async move {
                let _ = invoke_cmd("save_character")
                    .opt("id", Some(cid))
                    .arg("novel_id", nid)
                    .arg("name", cname)
                    .arg("aliases", caliases)
                    .arg("profile", json_str)
                    .send::<Character>()
                    .await;
                character.set(None); // close modal
                on_saved.run(());
            });
        }
    };

    let on_add_asset = move |_| {
        let mut list = assets.get();
        list.push(CharacterAssetItem {
            name: "新器物/道具".to_string(),
            kind: "武器".to_string(),
            note: "".to_string(),
        });
        assets.set(list);
    };

    let on_remove_asset = move |idx: usize| {
        let mut list = assets.get();
        if idx < list.len() {
            list.remove(idx);
            assets.set(list);
        }
    };

    view! {
        {move || if let Some(ch) = character.get() {
            let ch_name = ch.name.clone();
            view! {
                <ModalShell on_close=Callback::new(move |_| character.set(None)) overlay="z-50 items-center justify-center bg-black/60 backdrop-blur-xs p-4">
                    <div class="bg-[var(--surface-modal)] border border-[var(--border-color)] rounded-xl shadow-2xl w-full max-w-3xl max-h-[90vh] flex flex-col overflow-hidden">
                        // Modal Header
                        <div class="px-5 py-3.5 border-b border-[var(--border-color)] flex items-center justify-between bg-[var(--surface-subtle)]">
                            <div class="flex items-center gap-2">
                                <span class="text-xl">"💥"</span>
                                <div>
                                    <h3 class="text-sm font-bold text-[var(--text-primary)] flex items-center gap-2">
                                        <span>"角色 6 维全息解构："</span>
                                        <span class="text-[var(--accent-color)] font-extrabold">{ch_name}</span>
                                    </h3>
                                    <p class="text-[11px] text-[var(--text-muted)]">
                                        "机械爆炸图式立体拆解：灵魂核、外貌皮囊、言行性格、器物资产与隐秘死穴"
                                    </p>
                                </div>
                            </div>
                            <div class="flex items-center gap-2">
                                <button
                                    class="text-xs px-2.5 py-1 text-[var(--text-muted)] hover:text-[var(--text-primary)] rounded hover:bg-[var(--surface-subtle)] cursor-pointer transition-colors"
                                    on:click=move |_| character.set(None)
                                >
                                    "取消"
                                </button>
                                <button
                                    class="text-xs px-3.5 py-1 bg-[var(--accent-color)] hover:bg-[var(--accent-hover)] text-[var(--text-inverse)] font-semibold rounded shadow-xs cursor-pointer transition-colors"
                                    on:click=on_save
                                >
                                    "保存解构数据"
                                </button>
                            </div>
                        </div>

                        // Top Dimension Navigation Pills
                        <div class="px-5 py-2 border-b border-[var(--border-color)] bg-[var(--surface-subtle)] flex items-center justify-between gap-2 overflow-x-auto">
                            <div class="flex items-center gap-1.5">
                                {move || {
                                    const TABS: [(&str, &str, &str); 5] = [
                                        ("core", "🟣 灵魂核 (欲求/心魔)", "bg-[var(--accent-color)]"),
                                        ("appearance", "🟢 外貌与体态", "bg-[var(--accent-color)]"),
                                        ("voice", "🟡 性格与言行口癖", "bg-[var(--accent-color)]"),
                                        ("assets", "🔴 专属器物与资产", "bg-[var(--accent-color)]"),
                                        ("secret", "🔵 身份秘密与死穴", "bg-[var(--accent-color)]"),
                                    ];
                                    TABS
                                        .iter()
                                        .map(|(key, label, active)| {
                                            let key = *key;
                                            view! {
                                                <button
                                                    class=move || format!(
                                                        "px-2.5 py-1 rounded text-xs font-medium cursor-pointer transition-colors {}",
                                                        if active_dimension.get() == key {
                                                            format!("{} text-[var(--text-inverse)] shadow-2xs", active)
                                                        } else {
                                                            "bg-[var(--surface-raised)] text-[var(--text-secondary)] hover:bg-[var(--surface-subtle)]".to_string()
                                                        }
                                                    )
                                                    on:click=move |_| active_dimension.set(key.to_string())
                                                >
                                                    {*label}
                                                    {move || if key == "assets" {
                                                        view! { " (" {assets.get().len()} ")" }.into_any()
                                                    } else {
                                                        view! { <span></span> }.into_any()
                                                    }}
                                                </button>
                                            }
                                        })
                                        .collect::<Vec<_>>()
                                }}
                            </div>

                            // Faction & Importance Selector
                            <div class="flex items-center gap-2 text-xs shrink-0">
                                <label class="text-[var(--text-muted)] font-medium">"阵营:"</label>
                                <select
                                    class="bg-[var(--surface-raised)] border border-[var(--border-color)] rounded px-2 py-0.5 text-xs text-[var(--text-primary)]"
                                    prop:value=move || faction.get()
                                    on:change=move |ev| faction.set(event_target_value(&ev))
                                >
                                    <option value="默认阵营">"默认阵营"</option>
                                    <option value="主角团">"主角团 (橙色)"</option>
                                    <option value="宗门">"宗门/同盟 (绿色)"</option>
                                    <option value="宿敌">"宿敌/对立 (蓝色)"</option>
                                    <option value="中立">"中立/神秘 (紫色)"</option>
                                    <option value="羁绊">"特殊羁绊 (玫瑰红)"</option>
                                </select>
                            </div>
                        </div>

                        // Modal Body Content
                        <div class="flex-1 overflow-y-auto p-5 text-xs space-y-4">
                            {move || match active_dimension.get().as_str() {
                                "core" => view! {
                                    <div class="space-y-3.5">
                                        <div class="bg-[var(--surface-subtle)] p-3 rounded-lg border border-[var(--border-color)]">
                                            <span class="font-bold text-[var(--accent-color)] block mb-1">"🟣 灵魂核心剖析 (人物动机与成长弧光驱动器)"</span>
                                            <p class="text-[11px] text-[var(--accent-color)] leading-relaxed">
                                                "戏剧张力源自「渴望」与「心魔」的拉扯：人物以为自己想要 Want，但拯救他灵魂的往往是 Need。"
                                            </p>
                                        </div>

                                        <div class="grid grid-cols-2 gap-4">
                                            <div class="space-y-1">
                                                <label class="font-semibold text-[var(--text-secondary)]">"表面渴望 (Want - 外在追逐的目标):"</label>
                                                <textarea
                                                    class="w-full bg-[var(--surface-subtle)] border border-[var(--border-color)] rounded p-2 focus:ring-1 focus:ring-[var(--accent-color)] focus-visible:outline-hidden min-h-[70px]"
                                                    placeholder="如：夺回天下第一剑，为家族复仇，登临皇位……"
                                                    prop:value=move || core_desire.get()
                                                    on:input=move |ev| core_desire.set(event_target_value(&ev))
                                                ></textarea>
                                            </div>

                                            <div class="space-y-1">
                                                <label class="font-semibold text-[var(--text-secondary)]">"内在所需 (Need - 真正能救赎内心的东西):"</label>
                                                <textarea
                                                    class="w-full bg-[var(--surface-subtle)] border border-[var(--border-color)] rounded p-2 focus:ring-1 focus:ring-[var(--accent-color)] focus-visible:outline-hidden min-h-[70px]"
                                                    placeholder="如：学会相信同伴，放下对过去的执念，接纳不完美的自己……"
                                                    prop:value=move || core_need.get()
                                                    on:input=move |ev| core_need.set(event_target_value(&ev))
                                                ></textarea>
                                            </div>

                                            <div class="space-y-1">
                                                <label class="font-semibold text-[var(--text-secondary)]">"致命心魔/执念 (Flaw / The Lie):"</label>
                                                <textarea
                                                    class="w-full bg-[var(--surface-subtle)] border border-[var(--border-color)] rounded p-2 focus:ring-1 focus:ring-[var(--accent-color)] focus-visible:outline-hidden min-h-[70px]"
                                                    placeholder="如：曾遭恩师背叛剖心，深信世人皆不可信，随时准备先下手为强……"
                                                    prop:value=move || core_flaw.get()
                                                    on:input=move |ev| core_flaw.set(event_target_value(&ev))
                                                ></textarea>
                                            </div>

                                            <div class="space-y-1">
                                                <label class="font-semibold text-[var(--text-secondary)]">"行事底线/不可逾越之信条 (Principle):"</label>
                                                <textarea
                                                    class="w-full bg-[var(--surface-subtle)] border border-[var(--border-color)] rounded p-2 focus:ring-1 focus:ring-[var(--accent-color)] focus-visible:outline-hidden min-h-[70px]"
                                                    placeholder="如：决不伤及无辜妇孺，诺言一旦立下纵死不弃……"
                                                    prop:value=move || core_principle.get()
                                                    on:input=move |ev| core_principle.set(event_target_value(&ev))
                                                ></textarea>
                                            </div>
                                        </div>
                                    </div>
                                }.into_any(),

                                "appearance" => view! {
                                    <div class="space-y-3.5">
                                        <div class="bg-[var(--surface-subtle)] p-3 rounded-lg border border-[var(--border-color)]">
                                            <span class="font-bold text-[var(--success-color)] block mb-1">"🟢 外貌体态解构 (画面感与标志性动作记忆点)"</span>
                                            <p class="text-[11px] text-[var(--success-color)]">
                                                "读者记住一个角色，往往只需要 1 个视觉锚点（如异瞳/断眉）和 1 个标志性动作。"
                                            </p>
                                        </div>

                                        <div class="space-y-3">
                                            <div class="space-y-1">
                                                <label class="font-semibold text-[var(--text-secondary)]">"视觉锚点与核心体貌特征:"</label>
                                                <input
                                                    type="text"
                                                    class="w-full bg-[var(--surface-subtle)] border border-[var(--border-color)] rounded px-2.5 py-1.5 focus:ring-1 focus:ring-[var(--accent-color)] focus-visible:outline-hidden"
                                                    placeholder="如：满头如霜白发、盲目覆玄色锦绫、左颊有道浅浅剑痕"
                                                    prop:value=move || app_features.get()
                                                    on:input=move |ev| app_features.set(event_target_value(&ev))
                                                />
                                            </div>

                                            <div class="space-y-1">
                                                <label class="font-semibold text-[var(--text-secondary)]">"经典穿搭与外显气场风格:"</label>
                                                <input
                                                    type="text"
                                                    class="w-full bg-[var(--surface-subtle)] border border-[var(--border-color)] rounded px-2.5 py-1.5 focus:ring-1 focus:ring-[var(--accent-color)] focus-visible:outline-hidden"
                                                    placeholder="如：玄青色鹤氅宽袍、袖口用暗金线绣着残月，行动间带淡淡冷香"
                                                    prop:value=move || app_clothing.get()
                                                    on:input=move |ev| app_clothing.set(event_target_value(&ev))
                                                />
                                            </div>

                                            <div class="space-y-1">
                                                <label class="font-semibold text-[var(--text-secondary)]">"习惯性肢体动作/微表情:"</label>
                                                <textarea
                                                    class="w-full bg-[var(--surface-subtle)] border border-[var(--border-color)] rounded p-2 focus:ring-1 focus:ring-[var(--accent-color)] focus-visible:outline-hidden min-h-[60px]"
                                                    placeholder="如：沉思时会下意识用食指轻扣剑柄；说谎时眼神会微微下垂……"
                                                    prop:value=move || app_gestures.get()
                                                    on:input=move |ev| app_gestures.set(event_target_value(&ev))
                                                ></textarea>
                                            </div>
                                        </div>
                                    </div>
                                }.into_any(),

                                "voice" => view! {
                                    <div class="space-y-3.5">
                                        <div class="bg-[var(--surface-subtle)] p-3 rounded-lg border border-[var(--border-color)]">
                                            <span class="font-bold text-[var(--warning-color)] block mb-1">"🟡 性格与言行台词 (听觉特征与情绪爆发点)"</span>
                                        </div>

                                        <div class="space-y-3">
                                            <div class="space-y-1">
                                                <label class="font-semibold text-[var(--text-secondary)]">"说话语调与口吻风格:"</label>
                                                <input
                                                    type="text"
                                                    class="w-full bg-[var(--surface-subtle)] border border-[var(--border-color)] rounded px-2.5 py-1.5 focus:ring-1 focus:ring-[var(--accent-color)] focus-visible:outline-hidden"
                                                    placeholder="如：低沉清冷、带有一丝漫不经心的嘲弄感、从不轻易提高音量"
                                                    prop:value=move || voice_tone.get()
                                                    on:input=move |ev| voice_tone.set(event_target_value(&ev))
                                                />
                                            </div>

                                            <div class="space-y-1">
                                                <label class="font-semibold text-[var(--text-secondary)]">"经典口头禅 / 口癖:"</label>
                                                <input
                                                    type="text"
                                                    class="w-full bg-[var(--surface-subtle)] border border-[var(--border-color)] rounded px-2.5 py-1.5 focus:ring-1 focus:ring-[var(--accent-color)] focus-visible:outline-hidden"
                                                    placeholder="如：「世人皆苦，本座也不例外」、「有趣，但还不够」"
                                                    prop:value=move || voice_catchphrase.get()
                                                    on:input=move |ev| voice_catchphrase.set(event_target_value(&ev))
                                                />
                                            </div>

                                            <div class="space-y-1">
                                                <label class="font-semibold text-[var(--text-secondary)]">"情绪失控雷区 (一旦被触及必定爆发剧情高潮):"</label>
                                                <textarea
                                                    class="w-full bg-[var(--surface-subtle)] border border-[var(--border-color)] rounded p-2 focus:ring-1 focus:ring-[var(--accent-color)] focus-visible:outline-hidden min-h-[60px]"
                                                    placeholder="如：提及当年弑师惨案，或有人试图触碰其龙渊剑鞘时，瞬间杀机毕露"
                                                    prop:value=move || voice_triggers.get()
                                                    on:input=move |ev| voice_triggers.set(event_target_value(&ev))
                                                ></textarea>
                                            </div>
                                        </div>
                                    </div>
                                }.into_any(),

                                "assets" => view! {
                                    <div class="space-y-3.5">
                                        <div class="flex items-center justify-between bg-[var(--surface-subtle)] p-3 rounded-lg border border-[var(--border-color)]">
                                            <div>
                                                <span class="font-bold text-[var(--danger-color)] block mb-0.5">"🔴 随身专属器物、信物与底牌"</span>
                                                <p class="text-[11px] text-[var(--danger-color)]">"器物往往是剧情反转与伏笔信物的核心载体。"</p>
                                            </div>
                                            <button
                                                class="px-2.5 py-1 bg-[var(--danger-color)] hover:opacity-90 text-[var(--text-inverse)] rounded font-semibold text-xs cursor-pointer shadow-2xs"
                                                on:click=on_add_asset
                                            >
                                                "+ 新增器物"
                                            </button>
                                        </div>

                                        <div class="space-y-2">
                                            {move || {
                                                let list = assets.get();
                                                if list.is_empty() {
                                                    return view! {
                                                        <div class="text-center py-6 text-[var(--text-muted)] text-xs">
                                                            "暂无专属器物，点击右上角「+ 新增器物」"
                                                        </div>
                                                    }.into_any();
                                                }

                                                view! {
                                                    <div class="space-y-2">
                                                        {list.into_iter().enumerate().map(|(idx, item)| {
                                                            let item_name = RwSignal::new(item.name);
                                                            let item_kind = RwSignal::new(item.kind);
                                                            let item_note = RwSignal::new(item.note);

                                                            Effect::new(move |_| {
                                                                let n = item_name.get();
                                                                let k = item_kind.get();
                                                                let nt = item_note.get();
                                                                let mut cur = assets.get();
                                                                if idx < cur.len() {
                                                                    cur[idx] = CharacterAssetItem { name: n, kind: k, note: nt };
                                                                    assets.set(cur);
                                                                }
                                                            });

                                                            view! {
                                                                <div class="border border-[var(--border-color)] rounded-lg p-2.5 bg-[var(--surface-subtle)] flex items-center gap-2">
                                                                    <input
                                                                        type="text"
                                                                        class="w-32 bg-[var(--surface-modal)] border border-[var(--border-color)] rounded px-2 py-1 font-semibold text-[var(--text-primary)]"
                                                                        placeholder="道具名称"
                                                                        prop:value=move || item_name.get()
                                                                        on:input=move |ev| item_name.set(event_target_value(&ev))
                                                                    />
                                                                    <select
                                                                        class="w-24 bg-[var(--surface-modal)] border border-[var(--border-color)] rounded px-1.5 py-1 text-[var(--text-secondary)]"
                                                                        prop:value=move || item_kind.get()
                                                                        on:change=move |ev| item_kind.set(event_target_value(&ev))
                                                                    >
                                                                        <option value="武器">"武器"</option>
                                                                        <option value="信物">"信物"</option>
                                                                        <option value="功法">"功法秘籍"</option>
                                                                        <option value="坐骑/灵宠">"坐骑/灵宠"</option>
                                                                        <option value="资产/底牌">"资产/底牌"</option>
                                                                    </select>
                                                                    <input
                                                                        type="text"
                                                                        class="flex-1 bg-[var(--surface-modal)] border border-[var(--border-color)] rounded px-2 py-1 text-[var(--text-secondary)] placeholder:text-[var(--text-muted)]"
                                                                        placeholder="来历、特殊效果或象征意义……"
                                                                        prop:value=move || item_note.get()
                                                                        on:input=move |ev| item_note.set(event_target_value(&ev))
                                                                    />
                                                                    <button
                                                                        class="text-[var(--text-muted)] hover:text-[var(--danger-color)] p-1 rounded hover:bg-[var(--surface-subtle)] cursor-pointer"
                                                                        on:click=move |_| on_remove_asset(idx)
                                                                    >
                                                                        "✕"
                                                                    </button>
                                                                </div>
                                                            }
                                                        }).collect::<Vec<_>>()}
                                                    </div>
                                                }.into_any()
                                            }}
                                        </div>
                                    </div>
                                }.into_any(),

                                "secret" => view! {
                                    <div class="space-y-3.5">
                                        <div class="bg-[var(--surface-subtle)] p-3 rounded-lg border border-[var(--border-color)]">
                                            <span class="font-bold text-[var(--accent-color)] block mb-1">"🔵 身世隐秘与致命弱点死穴"</span>
                                            <p class="text-[11px] text-[var(--accent-color)]">"用来制造反转、逼入绝境以及盟友间的信任危机。"</p>
                                        </div>

                                        <div class="space-y-3">
                                            <div class="space-y-1">
                                                <label class="font-semibold text-[var(--text-secondary)]">"真实身份 / 隐藏身世 (Identity):"</label>
                                                <input
                                                    type="text"
                                                    class="w-full bg-[var(--surface-subtle)] border border-[var(--border-color)] rounded px-2.5 py-1.5 focus:ring-1 focus:ring-[var(--accent-color)] focus-visible:outline-hidden"
                                                    placeholder="如：前朝大炎覆灭皇室留下的唯一嫡脉遗孤、魔宗圣子"
                                                    prop:value=move || sec_identity.get()
                                                    on:input=move |ev| sec_identity.set(event_target_value(&ev))
                                                />
                                            </div>

                                            <div class="space-y-1">
                                                <label class="font-semibold text-[var(--text-secondary)]">"致命死穴 / 功法弱点 (Fatal Weakness):"</label>
                                                <input
                                                    type="text"
                                                    class="w-full bg-[var(--surface-subtle)] border border-[var(--border-color)] rounded px-2.5 py-1.5 focus:ring-1 focus:ring-[var(--accent-color)] focus-visible:outline-hidden"
                                                    placeholder="如：每月朔夜旧疾复发灵力尽失、极度畏火、不能闻到安息香气味"
                                                    prop:value=move || sec_weakness.get()
                                                    on:input=move |ev| sec_weakness.set(event_target_value(&ev))
                                                />
                                            </div>

                                            <div class="space-y-1">
                                                <label class="font-semibold text-[var(--text-secondary)]">"不可告人的核心秘密 (Hidden Secret):"</label>
                                                <textarea
                                                    class="w-full bg-[var(--surface-subtle)] border border-[var(--border-color)] rounded p-2 focus:ring-1 focus:ring-[var(--accent-color)] focus-visible:outline-hidden min-h-[60px]"
                                                    placeholder="如：他一直在暗中利用女主解开封印；当年救过他的恩人其实是被他亲手错杀……"
                                                    prop:value=move || sec_secret.get()
                                                    on:input=move |ev| sec_secret.set(event_target_value(&ev))
                                                ></textarea>
                                            </div>
                                        </div>
                                    </div>
                                }.into_any(),

                                _ => view! { <div></div> }.into_any(),
                            }}
                        </div>

                        // Footer with AI Polish and Raw Note backup
                        <div class="px-5 py-3 border-t border-[var(--border-color)] bg-[var(--surface-subtle)] flex items-center justify-between text-xs">
                            <div class="flex items-center gap-2">
                                <span class="text-[var(--text-muted)] font-medium">"AI 解构/润色:"</span>
                                <PolishButton module_key="character" content=raw_notes on_adopt=Callback::new(move |text| raw_notes.set(text)) />
                            </div>
                            <span class="text-[11px] text-[var(--text-muted)]">"数据已自动采用结构化 ExplodedProfile JSON 保存，兼容全系统"</span>
                        </div>
                    </div>
                </ModalShell>
            }.into_any()
        } else {
            view! { <div></div> }.into_any()
        }}
    }
}
