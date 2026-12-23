//! Dungeon-Run-Vorlage des Quest Builders.

use super::*;

// ---- Dungeon-Run-Vorlage ----
//
// Muster aus drei echten Runs des Servers (Beran_Eintritt.quest,
// Daemonenturm.quest, Teufelskatakomben.quest): NPC-Dialog warpt auf die
// Dungeon-Map, `when enter` startet Etage 1, jeder Etagen-Boss schaltet die
// nächste Etage frei, die letzte vergibt die Belohnung und wirft per
// Server-Timer alle raus.

#[derive(Clone, Debug, PartialEq, Default)]
pub struct DungeonFloor {
    pub regen_file: String,
    pub boss_vnum: String,
    pub entry_x: String,
    pub entry_y: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DungeonFormState {
    pub entry_npc_vnum: String,
    pub entry_chat_label: String,
    pub entry_title: String,
    pub entry_text: String,
    pub required_level: String,
    pub dungeon_map_index: String,
    pub map_index_range_start: String,
    pub map_index_range_end: String,
    pub exit_delay_seconds: String,
    pub reward_item_vnum: String,
    pub reward_item_count: String,
    pub reward_money: String,
    pub floors: Vec<DungeonFloor>,
}

impl Default for DungeonFormState {
    fn default() -> Self {
        Self {
            entry_npc_vnum: s(""),
            entry_chat_label: s("Run"),
            entry_title: s(""),
            entry_text: s(""),
            required_level: s("0"),
            dungeon_map_index: s(""),
            map_index_range_start: s(""),
            map_index_range_end: s(""),
            exit_delay_seconds: s("30"),
            reward_item_vnum: s(""),
            reward_item_count: s("1"),
            reward_money: s(""),
            floors: vec![DungeonFloor::default()],
        }
    }
}

fn in_range_guard(form: &DungeonFormState) -> String {
    format!(
        "pc.get_map_index() >= {} and pc.get_map_index() < {}",
        num_str(number_or0(&form.map_index_range_start)),
        num_str(number_or0(&form.map_index_range_end))
    )
}

pub fn generate_dungeon_quest(quest_name: &str, form: &DungeonFormState) -> String {
    let npc = number_or0(&form.entry_npc_vnum);
    let dungeon_map = num_str(number_or0(&form.dungeon_map_index));
    let required_level = number_or0(&form.required_level);
    let exit_delay = num_str(0f64.max(number_or0(&form.exit_delay_seconds)));
    let default_floors = [DungeonFloor::default()];
    let floors: &[DungeonFloor] = if form.floors.is_empty() { &default_floors } else { &form.floors };
    let n = |v: &str| num_str(number_or0(v));

    let mut lines: Vec<String> = vec![];
    lines.push(format!("quest {quest_name} begin"));
    lines.push(s("\tstate start begin"));

    lines.push(s("\t\t-- Einstieg: NPC-Dialog warpt auf die Dungeon-Map."));
    let mut entry: Vec<String> = vec![];
    if required_level > 0.0 {
        entry.push(format!("if pc.get_level() < {} then", num_str(required_level)));
        entry.push(format!("\tsay_title({})", lua_string(&form.entry_title)));
        entry.push(s("\tsay(\"Du bist noch nicht stark genug für diesen Run.\")"));
        entry.push(s("\treturn"));
        entry.push(s("end"));
    }
    entry.push(format!("say_title({})", lua_string(&form.entry_title)));
    entry.push(format!("say({})", lua_string(&form.entry_text)));
    entry.push(s("local enter = select(\"Betreten\", \"Abbrechen\")"));
    entry.push(s("if enter == 1 then"));
    entry.push(format!("\tpc.warp({} * 100, {} * 100, {dungeon_map})", n(&floors[0].entry_x), n(&floors[0].entry_y)));
    entry.push(s("end"));
    lines.push(format!("\t\twhen {} begin", chat_trigger(npc, &form.entry_chat_label)));
    lines.push(indent(&entry, 3));
    lines.push(s("\t\tend"));
    lines.push(s(""));

    lines.push(s("\t\t-- Ankunft in der Instanz: Etage 1 vorbereiten."));
    lines.push(s("\t\twhen enter begin"));
    lines.push(indent(
        &[
            format!("if {} then", in_range_guard(form)),
            s("\td.setf(\"level\", 1)"),
            format!("\td.regen_file({})", lua_string(&floors[0].regen_file)),
            s("end"),
        ],
        3,
    ));
    lines.push(s("\t\tend"));
    lines.push(s(""));

    for (index, floor) in floors.iter().enumerate() {
        let level = index + 1;
        let is_last = index == floors.len() - 1;
        let boss = n(&floor.boss_vnum);
        lines.push(format!(
            "\t\t-- Etage {level}: {}",
            if is_last { "Boss besiegen -> Run abschließen." } else { "Boss besiegen -> nächste Etage." }
        ));
        lines
            .push(format!("\t\twhen {boss}.kill with pc.in_dungeon() and {} and d.getf(\"level\") == {level} begin", in_range_guard(form)));
        let mut body = vec![s("d.clear_regen()")];
        if !is_last {
            let next = &floors[index + 1];
            body.push(format!("d.setf(\"level\", {})", level + 1));
            body.push(format!("d.jump_all({}, {})", n(&next.entry_x), n(&next.entry_y)));
            body.push(format!("d.regen_file({})", lua_string(&next.regen_file)));
        } else {
            let reward_vnum = number(&form.reward_item_vnum);
            if reward_vnum.is_finite() && reward_vnum > 0.0 {
                let count = max_or(1.0, &form.reward_item_count, 1.0);
                body.push(format!("game.drop_item_with_ownership({}, {})", num_str(reward_vnum), num_str(count)));
            }
            body.extend(money_line(&form.reward_money));
            body.push(s("notice_multiline(\"Der Run wurde erfolgreich abgeschlossen!\", d.notice)"));
            body.push(format!("server_timer(\"{quest_name}_exit\", {exit_delay}, d.get_map_index())"));
        }
        lines.push(indent(&body, 3));
        lines.push(s("\t\tend"));
        lines.push(s(""));
    }

    lines.push(s("\t\t-- Nach der Belohnung alle Spieler aus der Instanz werfen."));
    lines.push(format!("\t\twhen {quest_name}_exit.server_timer begin"));
    lines.push(indent(&["if d.select(get_server_timer_arg()) then", "\td.exit_all()", "end"], 3));
    lines.push(s("\t\tend"));

    lines.push(s("\tend"));
    lines.push(s("end"));
    lines.push(s(""));
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::super::tests::expect_balanced;
    use super::*;

    fn two_floor_form() -> DungeonFormState {
        DungeonFormState {
            entry_npc_vnum: s("9001"),
            dungeon_map_index: s("150"),
            map_index_range_start: s("660000"),
            map_index_range_end: s("670000"),
            floors: vec![
                DungeonFloor { boss_vnum: s("8031"), regen_file: s("data/dungeon/x/floor1.txt"), entry_x: s("100"), entry_y: s("100") },
                DungeonFloor { boss_vnum: s("8032"), regen_file: s("data/dungeon/x/floor2.txt"), entry_x: s("200"), entry_y: s("200") },
            ],
            reward_item_vnum: s("50"),
            reward_item_count: s("1"),
            ..Default::default()
        }
    }
    #[test]
    fn dungeon_balanced() {
        expect_balanced(&generate_dungeon_quest("test_run", &two_floor_form()));
    }
    #[test]
    fn dungeon_only_last_floor_exits() {
        let lua = generate_dungeon_quest("test_run", &two_floor_form());
        assert!(lua.contains("when 8031.kill with pc.in_dungeon()"));
        assert!(lua.contains("when 8032.kill with pc.in_dungeon()"));
        assert!(lua.contains("d.regen_file(\"data/dungeon/x/floor2.txt\")"));
        assert!(lua.contains("d.jump_all(200, 200)"));
        assert!(lua.contains("when test_run_exit.server_timer begin"));
        assert_eq!(lua.matches("d.exit_all()").count(), 1);
    }
    #[test]
    fn dungeon_respects_map_range() {
        let lua = generate_dungeon_quest("test_run", &two_floor_form());
        assert!(lua.matches("pc.get_map_index() >= 660000 and pc.get_map_index() < 670000").count() >= 2);
    }
    #[test]
    fn dungeon_falls_back_to_default_floor() {
        let lua = generate_dungeon_quest("empty_run", &DungeonFormState { floors: vec![], ..two_floor_form() });
        expect_balanced(&lua);
        assert!(lua.contains("when 0.kill with pc.in_dungeon()"));
    }
}
