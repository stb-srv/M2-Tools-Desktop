//! Mehrschritt-Vorlage des Quest Builders.

use super::*;

// ---- Mehrschritt-Vorlage ----
//
// Jeder Schritt ist ein eigener `state <name> begin...end`-Block, der
// Übergang läuft über `set_state(<name>)` (im Server-Quellcode verifiziert:
// questlua_quest.cpp/questpc.cpp). `__COMPLETE__` ist reine
// Namenskonvention. pc.getqf/setqf sind NICHT pro Zustand gescoped - jeder
// Kill-Schritt bekommt deshalb seinen eigenen Zähler (kill_count_stepN).

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum StepKind {
    Dialog,
    Collect,
    Kill,
    Use,
}

impl StepKind {
    pub const ALL: [StepKind; 4] = [StepKind::Dialog, StepKind::Collect, StepKind::Kill, StepKind::Use];

    pub fn id(self) -> &'static str {
        match self {
            StepKind::Dialog => "dialog",
            StepKind::Collect => "collect",
            StepKind::Kill => "kill",
            StepKind::Use => "use",
        }
    }

    pub fn from_id(id: &str) -> Option<StepKind> {
        Self::ALL.iter().copied().find(|k| k.id() == id)
    }

    pub fn label(self) -> &'static str {
        match self {
            StepKind::Dialog => "NPC-Dialog (mit optionaler Zwischenbelohnung)",
            StepKind::Collect => "Items abgeben",
            StepKind::Kill => "Monster töten",
            StepKind::Use => "Item benutzen",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct QuestStep {
    pub kind: StepKind,
    pub npc_vnum: String,
    pub chat_label: String,
    pub npc_title: String,
    pub dialog_text: String,
    pub required_item_vnum: String,
    pub required_item_count: String,
    pub success_text: String,
    pub fail_text: String,
    pub mob_vnum: String,
    pub required_kills: String,
    pub progress_text: String,
    pub use_item_vnum: String,
    pub use_text: String,
    /// Optionale Zwischenbelohnung - bei jeder Schritt-Art nutzbar.
    pub reward_item_vnum: String,
    pub reward_item_count: String,
    pub reward_money: String,
    /// Feste Bonus-Attribute auf dem Belohnungs-Item ("0" = ungenutzt).
    pub reward_attr_type: [String; 4],
    pub reward_attr_value: [String; 4],
}

impl Default for QuestStep {
    fn default() -> Self {
        Self {
            kind: StepKind::Dialog,
            npc_vnum: s(""),
            chat_label: s("Quest"),
            npc_title: s(""),
            dialog_text: s(""),
            required_item_vnum: s(""),
            required_item_count: s("1"),
            success_text: s(""),
            fail_text: s("Das reicht noch nicht."),
            mob_vnum: s(""),
            required_kills: s("10"),
            progress_text: s("Du hast %d von %d erledigt."),
            use_item_vnum: s(""),
            use_text: s(""),
            reward_item_vnum: s(""),
            reward_item_count: s("1"),
            reward_money: s(""),
            reward_attr_type: zeros(),
            reward_attr_value: zeros(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct MultiStepFormState {
    pub steps: Vec<QuestStep>,
    /// Wiederholbare Quest mit Cooldown (z.B. "alle 4 Tage") statt einmalig.
    pub repeatable: bool,
    pub cooldown_days: String,
}

pub const DEFAULT_COOLDOWN_DAYS: &str = "4";

impl Default for MultiStepFormState {
    fn default() -> Self {
        Self { steps: vec![QuestStep::default()], repeatable: false, cooldown_days: s(DEFAULT_COOLDOWN_DAYS) }
    }
}

/// Erster Schritt heißt immer "start", alle weiteren "step_N" (1-basiert).
fn state_name(index: usize) -> String {
    if index == 0 {
        s("start")
    } else {
        format!("step_{}", index + 1)
    }
}

fn next_state_name(index: usize, is_last: bool, repeatable: bool) -> String {
    if is_last {
        return s(if repeatable { "start" } else { "__COMPLETE__" });
    }
    state_name(index + 1)
}

fn step_reward_lines(step: &QuestStep) -> Vec<String> {
    let mut lines = vec![];
    let item_vnum = number(&step.reward_item_vnum);
    let has_attrs = step.reward_attr_type.iter().any(|t| number_or0(t) > 0.0);
    if item_vnum.is_finite() && item_vnum > 0.0 {
        let count = num_str(max_or(1.0, &step.reward_item_count, 1.0));
        if has_attrs {
            lines.push(format!("pc.give_item2_select({}, {count})", num_str(item_vnum)));
            lines.extend(attr_lines(&step.reward_attr_type, &step.reward_attr_value));
        } else {
            lines.push(format!("pc.give_item2({}, {count})", num_str(item_vnum)));
        }
    }
    lines.extend(money_line(&step.reward_money));
    lines
}

/// Cooldown-Bedingung für den Eintritt in Schritt 0 einer wiederholbaren Quest.
fn cooldown_guard_expr(days: f64) -> String {
    format!("pc.getqf(\"last_complete\") == 0 or get_time() - pc.getqf(\"last_complete\") >= {}", num_str(0f64.max(days) * 86400.0))
}

fn cooldown_wait_block(trigger: &str, guard: &str) -> Vec<String> {
    vec![
        format!("when {trigger} with not ({guard}) begin"),
        indent(&[format!("say({})", lua_string("Diese Quest ist noch nicht wieder verfügbar."))], 1),
        s("end"),
    ]
}

fn with_guard(guard: Option<&str>) -> String {
    guard.map(|g| format!(" with {g}")).unwrap_or_default()
}

fn finish(mut lines: Vec<String>, trigger: &str, guard: Option<&str>) -> Vec<String> {
    if let Some(g) = guard {
        lines.extend(cooldown_wait_block(trigger, g));
    }
    lines
}

fn dialog_step_lines(step: &QuestStep, next: &str, extra: &[String], guard: Option<&str>) -> Vec<String> {
    let trigger = chat_trigger(number_or0(&step.npc_vnum), &step.chat_label);
    let mut body = vec![format!("say_title({})", lua_string(&step.npc_title)), format!("say({})", lua_string(&step.dialog_text))];
    body.extend(step_reward_lines(step));
    body.extend(extra.iter().cloned());
    body.push(format!("set_state({next})"));
    let lines = vec![format!("when {trigger}{} begin", with_guard(guard)), indent(&body, 1), s("end")];
    finish(lines, &trigger, guard)
}

fn collect_step_lines(step: &QuestStep, next: &str, extra: &[String], guard: Option<&str>) -> Vec<String> {
    let required_vnum = num_str(number_or0(&step.required_item_vnum));
    let required_count = num_str(max_or(1.0, &step.required_item_count, 1.0));
    let trigger = chat_trigger(number_or0(&step.npc_vnum), &step.chat_label);
    let mut success = vec![
        format!("say_title({})", lua_string(&step.npc_title)),
        format!("say({})", lua_string(&step.success_text)),
        format!("pc.remove_item({required_vnum}, {required_count})"),
    ];
    success.extend(step_reward_lines(step));
    success.extend(extra.iter().cloned());
    success.push(format!("set_state({next})"));
    let fail = [format!("say_title({})", lua_string(&step.npc_title)), format!("say({})", lua_string(&step.fail_text))];
    let lines = vec![
        format!("when {trigger}{} begin", with_guard(guard)),
        format!("\tif pc.count_item({required_vnum}) >= {required_count} then"),
        indent(&success, 2),
        s("\telse"),
        indent(&fail, 2),
        s("\tend"),
        s("end"),
    ];
    finish(lines, &trigger, guard)
}

fn kill_step_lines(step: &QuestStep, index: usize, next: &str, extra: &[String], guard: Option<&str>) -> Vec<String> {
    let mob = num_str(number_or0(&step.mob_vnum));
    let kills = num_str(max_or(1.0, &step.required_kills, 1.0));
    let qf = lua_string(&format!("kill_count_step{index}"));
    let trigger = chat_trigger(number_or0(&step.npc_vnum), &step.chat_label);
    let progress = [
        format!("say_title({})", lua_string(&step.npc_title)),
        format!("say(string.format({}, pc.getqf({qf}), {kills}))", lua_string(&step.progress_text)),
    ];
    let mut success = vec![format!("say_title({})", lua_string(&step.npc_title)), format!("say({})", lua_string(&step.success_text))];
    success.extend(step_reward_lines(step));
    success.extend(extra.iter().cloned());
    success.push(format!("set_state({next})"));
    let guard_suffix = guard.map(|g| format!(" and ({g})")).unwrap_or_default();
    let lines = vec![
        format!("when {trigger} with pc.getqf({qf}) < {kills}{guard_suffix} begin"),
        indent(&progress, 1),
        s("end"),
        format!("when {trigger} with pc.getqf({qf}) >= {kills}{guard_suffix} begin"),
        indent(&success, 1),
        s("end"),
        format!("when {mob}.kill begin"),
        format!("\tif pc.getqf({qf}) < {kills} then"),
        format!("\t\tpc.setqf({qf}, pc.getqf({qf}) + 1)"),
        s("\tend"),
        s("end"),
    ];
    finish(lines, &trigger, guard)
}

fn use_step_lines(step: &QuestStep, next: &str, extra: &[String], guard: Option<&str>) -> Vec<String> {
    let trigger = format!("{}.use", num_str(number_or0(&step.use_item_vnum)));
    let mut body = vec![format!("say({})", lua_string(&step.use_text))];
    body.extend(step_reward_lines(step));
    body.extend(extra.iter().cloned());
    body.push(format!("set_state({next})"));
    let lines = vec![format!("when {trigger}{} begin", with_guard(guard)), indent(&body, 1), s("end")];
    finish(lines, &trigger, guard)
}

pub fn generate_multi_step_quest(quest_name: &str, form: &MultiStepFormState) -> String {
    let default_steps = [QuestStep::default()];
    let steps: &[QuestStep] = if form.steps.is_empty() { &default_steps } else { &form.steps };
    let cooldown_days = 0f64.max(number_or0(&form.cooldown_days));
    let cooldown_guard = form.repeatable.then(|| cooldown_guard_expr(cooldown_days));

    let mut lines = vec![format!("quest {quest_name} begin")];
    for (index, step) in steps.iter().enumerate() {
        let is_last = index == steps.len() - 1;
        let next = next_state_name(index, is_last, form.repeatable);
        let mut extra: Vec<String> = vec![];
        if is_last && form.repeatable {
            extra.push(s("pc.setqf(\"last_complete\", get_time())"));
            for (i, st) in steps.iter().enumerate() {
                if st.kind == StepKind::Kill {
                    extra.push(format!("pc.setqf({}, 0)", lua_string(&format!("kill_count_step{i}"))));
                }
            }
        }
        lines.push(format!("\t-- Schritt {}{}", index + 1, if is_last { " (Abschluss)" } else { "" }));
        lines.push(format!("\tstate {} begin", state_name(index)));
        let guard = if index == 0 { cooldown_guard.as_deref() } else { None };
        let step_lines = match step.kind {
            StepKind::Dialog => dialog_step_lines(step, &next, &extra, guard),
            StepKind::Collect => collect_step_lines(step, &next, &extra, guard),
            StepKind::Kill => kill_step_lines(step, index, &next, &extra, guard),
            StepKind::Use => use_step_lines(step, &next, &extra, guard),
        };
        lines.push(indent(&step_lines, 2));
        lines.push(s("\tend"));
        lines.push(s(""));
    }
    // Terminaler Zustand - bei einer wiederholbaren Quest nie erreicht.
    if !form.repeatable {
        lines.push(s("\tstate __COMPLETE__ begin"));
        lines.push(s("\tend"));
    }
    lines.push(s("end"));
    lines.push(s(""));
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::super::tests::expect_balanced;
    use super::*;

    fn base_step(kind: StepKind) -> QuestStep {
        QuestStep { kind, npc_vnum: s("9001"), chat_label: s("Quest"), npc_title: s("Testwirt"), ..Default::default() }
    }
    fn dialog_step() -> QuestStep {
        QuestStep { dialog_text: s("Hallo!"), ..base_step(StepKind::Dialog) }
    }
    fn collect_step() -> QuestStep {
        QuestStep { required_item_vnum: s("100"), required_item_count: s("5"), ..base_step(StepKind::Collect) }
    }
    fn kill_step() -> QuestStep {
        QuestStep { mob_vnum: s("101"), required_kills: s("5"), ..base_step(StepKind::Kill) }
    }
    fn use_step() -> QuestStep {
        QuestStep { kind: StepKind::Use, use_item_vnum: s("300"), use_text: s("Bumm!"), ..Default::default() }
    }
    fn form(steps: Vec<QuestStep>) -> MultiStepFormState {
        MultiStepFormState { steps, repeatable: false, cooldown_days: s("4") }
    }
    fn repeat_form(steps: Vec<QuestStep>, days: &str) -> MultiStepFormState {
        MultiStepFormState { steps, repeatable: true, cooldown_days: s(days) }
    }
    #[test]
    fn multi_wraps_each_step_and_complete_state() {
        let lua = generate_multi_step_quest("multi_quest", &form(vec![dialog_step(), collect_step(), kill_step()]));
        assert!(lua.starts_with("quest multi_quest begin"));
        assert!(lua.contains("state start begin"));
        assert!(lua.contains("state step_2 begin"));
        assert!(lua.contains("state step_3 begin"));
        assert!(lua.contains("state __COMPLETE__ begin"));
        expect_balanced(&lua);
    }
    #[test]
    fn multi_dialog_advances() {
        let lua = generate_multi_step_quest("d", &form(vec![dialog_step(), use_step()]));
        assert!(lua.contains("when 9001.chat.\"Quest\" begin"));
        assert!(lua.contains("set_state(step_2)"));
        expect_balanced(&lua);
    }
    #[test]
    fn multi_collect_step() {
        let lua = generate_multi_step_quest("c", &form(vec![collect_step(), use_step()]));
        assert!(lua.contains("when 9001.chat.\"Quest\" begin"));
        assert!(lua.contains("if pc.count_item(100) >= 5 then"));
        assert!(lua.contains("pc.remove_item(100, 5)"));
        assert!(lua.contains("set_state(step_2)"));
        expect_balanced(&lua);
    }
    #[test]
    fn multi_kill_uses_namespaced_counter() {
        let lua = generate_multi_step_quest("k", &form(vec![kill_step(), use_step()]));
        assert!(lua.contains("when 101.kill begin"));
        assert!(lua.contains("pc.getqf(\"kill_count_step0\")"));
        assert!(!lua.contains("pc.getqf(\"kill_count\")"));
        expect_balanced(&lua);
    }
    #[test]
    fn multi_use_last_completes() {
        let lua = generate_multi_step_quest("u", &form(vec![dialog_step(), use_step()]));
        assert!(lua.contains("when 300.use begin"));
        assert!(lua.contains("say(\"Bumm!\")"));
        assert!(lua.contains("set_state(__COMPLETE__)"));
        expect_balanced(&lua);
    }
    #[test]
    fn multi_chains_three_steps() {
        let lua = generate_multi_step_quest("chain", &form(vec![dialog_step(), collect_step(), kill_step()]));
        assert!(lua.contains("set_state(step_2)"));
        assert!(lua.contains("set_state(step_3)"));
        assert!(lua.contains("set_state(__COMPLETE__)"));
        assert!(!lua.contains("state step_4 begin"));
        expect_balanced(&lua);
    }
    #[test]
    fn multi_two_kill_steps_distinct_counters() {
        let lua = generate_multi_step_quest(
            "double_kill",
            &form(vec![kill_step(), dialog_step(), QuestStep { mob_vnum: s("202"), ..kill_step() }]),
        );
        assert!(lua.contains("pc.getqf(\"kill_count_step0\")"));
        assert!(lua.contains("pc.getqf(\"kill_count_step2\")"));
        expect_balanced(&lua);
    }
    #[test]
    fn multi_empty_falls_back() {
        let lua = generate_multi_step_quest("empty_multi", &form(vec![]));
        expect_balanced(&lua);
        assert!(lua.contains("state start begin"));
        assert!(lua.contains("state __COMPLETE__ begin"));
    }
    #[test]
    fn repeatable_gates_only_step0() {
        let lua = generate_multi_step_quest("repeat_quest", &repeat_form(vec![dialog_step(), use_step()], "4"));
        let expr = "pc.getqf(\"last_complete\") == 0 or get_time() - pc.getqf(\"last_complete\") >= 345600";
        assert!(lua.contains(&format!("when 9001.chat.\"Quest\" with {expr} begin")));
        assert!(lua.contains(&format!("when 9001.chat.\"Quest\" with not ({expr}) begin")));
        assert!(lua.contains("when 300.use begin"));
        assert!(!lua.contains("300.use with"));
        expect_balanced(&lua);
    }
    #[test]
    fn repeatable_loops_back() {
        let lua = generate_multi_step_quest("repeat_quest", &repeat_form(vec![dialog_step(), use_step()], "1"));
        assert!(lua.contains("set_state(start)"));
        assert!(!lua.contains("__COMPLETE__"));
        assert!(lua.contains("pc.setqf(\"last_complete\", get_time())"));
        expect_balanced(&lua);
    }
    #[test]
    fn repeatable_resets_kill_counters() {
        let lua = generate_multi_step_quest(
            "repeat_kill",
            &repeat_form(vec![kill_step(), dialog_step(), QuestStep { mob_vnum: s("202"), ..kill_step() }], "2"),
        );
        assert!(lua.contains("pc.setqf(\"kill_count_step0\", 0)"));
        assert!(lua.contains("pc.setqf(\"kill_count_step2\", 0)"));
        expect_balanced(&lua);
    }
    #[test]
    fn repeatable_kill_first_gates_all_chat_triggers() {
        let lua = generate_multi_step_quest("repeat_kill_first", &repeat_form(vec![kill_step(), use_step()], "1"));
        let expr = "pc.getqf(\"last_complete\") == 0 or get_time() - pc.getqf(\"last_complete\") >= 86400";
        assert!(lua.contains(&format!("pc.getqf(\"kill_count_step0\") < 5 and ({expr})")));
        assert!(lua.contains(&format!("pc.getqf(\"kill_count_step0\") >= 5 and ({expr})")));
        assert!(lua.contains(&format!("when 9001.chat.\"Quest\" with not ({expr}) begin")));
        expect_balanced(&lua);
    }
    #[test]
    fn attr_reward_uses_give_item2_select() {
        let mut st = collect_step();
        st.reward_item_vnum = s("700010");
        st.reward_item_count = s("1");
        st.reward_attr_type[0] = s("1");
        st.reward_attr_value[0] = s("250");
        let lua = generate_multi_step_quest("attr_reward", &form(vec![st]));
        assert!(lua.contains("pc.give_item2_select(700010, 1)"));
        assert!(lua.contains("item.set_value(0, 1, 250)"));
        assert!(!lua.contains("pc.give_item2(700010"));
        expect_balanced(&lua);
    }
    #[test]
    fn plain_reward_without_attrs() {
        let st = QuestStep { reward_item_vnum: s("40"), reward_item_count: s("3"), ..collect_step() };
        let lua = generate_multi_step_quest("plain_reward", &form(vec![st]));
        assert!(lua.contains("pc.give_item2(40, 3)"));
        assert!(!lua.contains("item.set_value"));
        expect_balanced(&lua);
    }
}
