use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct DialogueChoice {
    pub label: &'static str,
    pub faction: &'static str,
    pub rep_change: i32,
    pub next_text: &'static str,
}

#[derive(Debug, Clone)]
pub struct DialogueData {
    pub id: &'static str,
    pub speaker: &'static str,
    pub speaker_color: [u8; 3],
    pub text: &'static str,
    pub choices: Vec<DialogueChoice>,
}

pub fn get_dialogues() -> HashMap<&'static str, DialogueData> {
    let mut map = HashMap::new();

    map.insert("act1_choice1", DialogueData {
        id: "act1_choice1",
        speaker: "COLLECTIVE MINER \u{2014} Kael",
        speaker_color: [0, 206, 209],
        text: "\"Our drill ship is venting atmo. Dominion picked us clean before you showed up. We just need a window to jump. You going to give us that, or walk away like the rest?\"",
        choices: vec![
            DialogueChoice {
                label: "Cover their escape.",
                faction: "collective",
                rep_change: 15,
                next_text: "\"We'll remember this. The Collective doesn't forget debts.\"",
            },
            DialogueChoice {
                label: "Not your problem.",
                faction: "dominion",
                rep_change: 5,
                next_text: "\"Figured. Another mercenary. Good luck when the Silence comes for you too.\"",
            },
            DialogueChoice {
                label: "Demand payment first.",
                faction: "neutral",
                rep_change: 0,
                next_text: "\"Fine. 30 scrap. You earn it.\"",
            },
        ],
    });

    map.insert("act1_boss_aftermath", DialogueData {
        id: "act1_boss_aftermath",
        speaker: "DOMINION ENVOY \u{2014} Commander Veth",
        speaker_color: [255, 215, 0],
        text: "\"Impressive work. The Omen was a symbol \u{2014} now it's debris. The Dominion has uses for pilots with your... discretion. Join us, or get out of our space.\"",
        choices: vec![
            DialogueChoice {
                label: "Accept the Dominion's offer.",
                faction: "dominion",
                rep_change: 20,
                next_text: "\"Wise. Report to sector command. You'll be compensated.\"",
            },
            DialogueChoice {
                label: "Refuse. Work alone.",
                faction: "neutral",
                rep_change: 0,
                next_text: "\"Neutrality is a luxury that won't last. Remember I gave you the choice.\"",
            },
        ],
    });

    map.insert("act1_anomaly", DialogueData {
        id: "act1_anomaly",
        speaker: "UNKNOWN SIGNAL",
        speaker_color: [138, 43, 226],
        text: "\"...you found the marker. You are... unexpected. The conflict you fight in is a footnote. What we watch is older. Stay aware, pilot.\"",
        choices: vec![
            DialogueChoice {
                label: "Acknowledge the signal.",
                faction: "silence",
                rep_change: 10,
                next_text: "\"Good. We will speak again.\"",
            },
            DialogueChoice {
                label: "Cut the channel.",
                faction: "neutral",
                rep_change: 0,
                next_text: "Static. Then silence.",
            },
        ],
    });

    map.insert("act2_boss_victory", DialogueData {
        id: "act2_boss_victory",
        speaker: "THE SILENCE",
        speaker_color: [138, 43, 226],
        text: "\"You broke the construct. But you only silenced a messenger. The rift remains. Whatever watches from the other side... it knows your name now.\"",
        choices: vec![
            DialogueChoice {
                label: "I'll be ready.",
                faction: "silence",
                rep_change: 5,
                next_text: "The rift pulses once. Then stillness. For now.",
            },
            DialogueChoice {
                label: "Let it come.",
                faction: "neutral",
                rep_change: 0,
                next_text: "Silence. The kind that presses against your hull like a living thing.",
            },
        ],
    });

    map
}
