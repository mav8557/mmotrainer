use leptos::mount::mount_to_body;
use leptos::prelude::*;

fn generate_phone() -> String {
    let d = || (js_sys::Math::random() * 10.0) as u32;
    format!(
        "{}{}{}-{}{}{}-{}{}{}{}",
        d(), d(), d(),
        d(), d(), d(),
        d(), d(), d(), d()
    )
}

fn get_storage() -> Option<web_sys::Storage> {
    let w = web_sys::window()?;
    let s = w.local_storage().ok()??;
    Some(s)
}

fn save_time(ms: f64) {
    let Some(storage) = get_storage() else { return };
    let existing = storage
        .get_item("mmotrainer_times")
        .ok()
        .flatten()
        .unwrap_or_default();
    let new_val = if existing.is_empty() {
        format!("{}", ms as u64)
    } else {
        format!("{},{}", existing, ms as u64)
    };
    let _ = storage.set_item("mmotrainer_times", &new_val);
}

fn load_times() -> Vec<f64> {
    let Some(storage) = get_storage() else {
        return vec![];
    };
    storage
        .get_item("mmotrainer_times")
        .ok()
        .flatten()
        .unwrap_or_default()
        .split(',')
        .filter(|s| !s.is_empty())
        .filter_map(|s| s.parse::<f64>().ok())
        .collect()
}

#[component]
fn App() -> impl IntoView {
    let target = RwSignal::new(generate_phone());
    let input_val = RwSignal::new(String::new());
    let start_time = RwSignal::new(Option::<f64>::None);
    let elapsed_ms = RwSignal::new(0.0_f64);
    let is_done = RwSignal::new(false);
    let history = RwSignal::new(load_times());

    let input_class_correct = move || input_val.get() == target.get();

    let input_class_wrong = move || {
        let inp = input_val.get();
        let tgt = target.get();
        !inp.is_empty() && inp != tgt && !tgt.starts_with(&inp)
    };

    let timer_text = move || {
        if start_time.get().is_none() {
            String::new()
        } else {
            format!("Time: {:.2}s", elapsed_ms.get() / 1000.0)
        }
    };

    let on_input = move |ev| {
        let val = event_target_value(&ev);
        if !is_done.get() && start_time.get().is_none() && !val.is_empty() {
            start_time.set(Some(js_sys::Date::now()));
        }
        if let Some(t0) = start_time.get() {
            elapsed_ms.set(js_sys::Date::now() - t0);
        }
        input_val.set(val.clone());
        if val == target.get() && !is_done.get() {
            let ms = elapsed_ms.get();
            save_time(ms);
            history.update(|h| h.insert(0, ms));
            is_done.set(true);
        }
    };

    let on_next = move |_| {
        target.set(generate_phone());
        input_val.set(String::new());
        start_time.set(None);
        elapsed_ms.set(0.0);
        is_done.set(false);
    };

    view! {
        <h1>"MMO Trainer"</h1>

        <div class="label">"Type this:"</div>
        <div class="target">{move || target.get()}</div>

        <input
            type="text"
            placeholder="start typing..."
            prop:value=move || input_val.get()
            on:input=on_input
            disabled=move || is_done.get()
            class:correct=input_class_correct
            class:wrong=input_class_wrong
            autofocus="true"
        />

        <div class="timer">{timer_text}</div>

        <Show
            when=move || is_done.get()
            fallback=|| ()
        >
            <div class="result">
                {move || format!("Done! {:.2}s", elapsed_ms.get() / 1000.0)}
            </div>
            <button class="next-btn" on:click=on_next>"Next →"</button>
        </Show>

        <hr />
        <h2>"History"</h2>
        <Show
            when=move || !history.get().is_empty()
            fallback=|| view! { <p class="label">"No attempts yet."</p> }
        >
            <ol class="history-list">
                {move || {
                    history
                        .get()
                        .into_iter()
                        .enumerate()
                        .map(|(i, ms)| {
                            view! {
                                <li>
                                    <span class="rank">{i + 1}"."</span>
                                    {format!("{:.2}s", ms / 1000.0)}
                                </li>
                            }
                        })
                        .collect::<Vec<_>>()
                }}
            </ol>
        </Show>
    }
}

fn main() {
    mount_to_body(App);
}
