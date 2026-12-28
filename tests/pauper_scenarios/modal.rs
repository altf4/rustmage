use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;

#[test]
fn each_mode_and_legal_combination_resolves_its_own_targets() {
    #[rustfmt::skip]
    let cases=[
("Blue Elemental Blast",0,"Shivan Dragon","spell","",""),
("Blue Elemental Blast",1,"Shivan Dragon","kill","",""),
("Red Elemental Blast",0,"Air Elemental","spell","",""),
("Red Elemental Blast",1,"Air Elemental","kill","",""),
("Steel Sabotage",0,"Bone Saw","spell","",""),
("Steel Sabotage",1,"Bone Saw","bounce","",""),
("Cast into the Fire",0,"Hill Giant","d1","",""),
("Cast into the Fire",1,"Bone Saw","exile","",""),
("Active Volcano",0,"Air Elemental","kill","",""),
("Active Volcano",1,"Island","bounce","",""),
("Flash Flood",0,"Shivan Dragon","kill","",""),
("Flash Flood",1,"Mountain","bounce","",""),
("Alley Evasion",0,"Hill Giant","1/2","",""),
("Alley Evasion",1,"Hill Giant","bounce","",""),
("Branching Bolt",0,"Shivan Dragon","d3","",""),
("Branching Bolt",1,"Colossal Dreadmaw","d3","",""),
("Branching Bolt",2,"Shivan Dragon","d3","Colossal Dreadmaw","d3"),
("Chaos Charm",0,"Wall of Wood","kill","",""),
("Chaos Charm",1,"Hill Giant","d1","",""),
("Chaos Charm",2,"Hill Giant","haste","",""),
("Consult the Necrosages",0,"","draw_player","",""),
("Consult the Necrosages",1,"","discard","",""),
("Consuming Bonfire",0,"Shivan Dragon","d4","",""),
("Consuming Bonfire",1,"Gnarlbark Elm","kill","",""),
("Crushing Vines",0,"Shivan Dragon","kill","",""),
("Crushing Vines",1,"Bone Saw","kill","",""),
("Fever Charm",0,"Hill Giant","haste","",""),
("Fever Charm",1,"Hill Giant","2/0","",""),
("Fever Charm",2,"Aegis Sculptor","wizard","",""),
("Fissure Vent",0,"Bone Saw","kill","",""),
("Fissure Vent",1,"Evolving Wilds","kill","",""),
("Fissure Vent",2,"Bone Saw","kill","Evolving Wilds","kill"),
("Fortify",0,"Hill Giant","team_power","",""),
("Fortify",1,"Hill Giant","team_toughness","",""),
("Fortuitous Find",0,"Bone Saw","recover","",""),
("Fortuitous Find",1,"Hill Giant","recover","",""),
("Fortuitous Find",2,"Bone Saw","recover","Hill Giant","recover"),
("Ghoulcaller's Chant",0,"Hill Giant","recover","",""),
("Ghoulcaller's Chant",1,"Crow of Dark Tidings","recover2","",""),
("March of the Drowned",0,"Hill Giant","recover","",""),
("March of the Drowned",1,"Bigfin Bouncer","recover2","",""),
("Go Forth",0,"","search","",""),
("Go Forth",1,"Hill Giant","2/2","",""),
("Hull Breach",0,"Bone Saw","kill","",""),
("Hull Breach",1,"Glorious Anthem","kill","",""),
("Hull Breach",2,"Bone Saw","kill","Glorious Anthem","kill"),
("Izzet Charm",0,"Bone Saw","tax","",""),
("Izzet Charm",1,"Hill Giant","d2","",""),
("Izzet Charm",2,"","loot","",""),
("Midnight Charm",0,"Hill Giant","drain","",""),
("Midnight Charm",1,"Hill Giant","first","",""),
("Midnight Charm",2,"Hill Giant","tap","",""),
("Misery Charm",0,"Abzan Devotee","kill","",""),
("Misery Charm",1,"Abzan Devotee","recover","",""),
("Misery Charm",2,"","lose","",""),
("Parch",0,"Hill Giant","d2","",""),
("Parch",1,"Air Elemental","blue","",""),
("Soul Manipulation",0,"Hill Giant","spell","",""),
("Soul Manipulation",1,"Hill Giant","recover","",""),
("Soul Manipulation",2,"Hill Giant","spell","Hill Giant","recover"),
("Soul Read",0,"Hill Giant","tax","",""),
("Soul Read",1,"","draw","",""),
("Take Down",0,"Shivan Dragon","d4","",""),
("Take Down",1,"Shivan Dragon","team_damage","",""),
("Thunderbolt",0,"","hit","",""),
("Thunderbolt",1,"Shivan Dragon","d4","",""),
("Umezawa's Charm",0,"Hill Giant","2/2","",""),
("Umezawa's Charm",1,"Hill Giant","-1/-1","",""),
("Umezawa's Charm",2,"","life","",""),
("Vandalize",0,"Bone Saw","kill","",""),
("Vandalize",1,"Forest","kill","",""),
("Vandalize",2,"Bone Saw","kill","Forest","kill"),
("You're Confronted by Robbers",0,"Hill Giant","tap","",""),
("You're Confronted by Robbers",1,"","soldiers","",""),
    ];
    for (name, mode, first, action, second, other) in cases {
        let mut g = scenario(P);
        let spell = put(&mut g, P, name, Zone::Hand);
        let basic = put(&mut g, P, "Plains", Zone::Library);
        for _ in 0..2 {
            put(&mut g, P.other(), "Island", Zone::Hand);
        }
        let mut expected = Vec::new();
        let mut targets = Vec::new();
        for (fixture, kind) in [(first, action), (second, other)] {
            if kind.is_empty() {
                continue;
            }
            if fixture.is_empty() {
                if matches!(kind, "draw_player" | "discard" | "lose" | "hit") {
                    targets.push(Target::Player(P.other()));
                }
                continue;
            }
            for _ in 0..if kind == "recover2" { 2 } else { 1 } {
                let zone = match kind {
                    "spell" | "tax" => Zone::Hand,
                    "recover" | "recover2" => Zone::Graveyard,
                    _ => Zone::Battlefield,
                };
                let subject = put(&mut g, P, fixture, zone);
                if zone == Zone::Hand {
                    cast(&mut g, subject, None);
                    targets.push(Target::Spell(subject));
                } else if !kind.starts_with("team") {
                    targets.push(Target::Card(subject));
                }
                expected.push((subject, kind));
            }
        }
        g.state.players[0].mana = [8; 6];
        act(&mut g, Action::AnnounceCast { card: spell });
        act(&mut g, Action::ChooseMode { mode });
        crate::flows::choose_targets(&mut g, &targets);
        pay(&mut g);
        super::keywords::pass_pair(&mut g);
        if action == "tax" {
            act(&mut g, Action::DeclineResolutionMana);
        }
        if action == "search" {
            act(&mut g, Action::ChooseSearch { card: basic });
            if g.legal_actions().contains(&Action::FinishSearch) {
                act(&mut g, Action::FinishSearch);
            }
        }
        while g
            .legal_actions()
            .iter()
            .any(|a| matches!(a, Action::Discard { .. }))
        {
            choose(&mut g, |a| matches!(a, Action::Discard { .. }));
        }
        settle(&mut g);
        match action {
            "life" => assert_eq!(g.state.players[0].life, 22),
            "search" => assert_eq!(g.object_view(basic).zone, Zone::Hand),
            "lose" => assert_eq!(g.state.players[1].life, 18),
            "hit" => assert_eq!(g.state.players[1].life, 17),
            "draw_player" => assert_eq!(g.state.players[1].cards_drawn_this_turn, 2),
            "discard" => assert!(
                !g.state
                    .objects
                    .iter()
                    .any(|o| o.owner == P.other() && o.zone == Zone::Hand)
            ),
            "draw" | "loot" => {
                assert_eq!(g.state.players[0].cards_drawn_this_turn, 2);
                if action == "loot" {
                    assert!(
                        !g.state
                            .objects
                            .iter()
                            .any(|o| o.owner == P && o.zone == Zone::Hand)
                    );
                }
            }
            "soldiers" => assert_eq!(
                crate::flows::tokens(&g, P, Card::from_catalogue_id(5318)).len(),
                3
            ),
            _ => {}
        }
        for (id, kind) in expected {
            match kind {
                "kill" | "tax" | "spell" | "wizard" | "blue" => {
                    assert_eq!(g.object_view(id).zone, Zone::Graveyard, "{name} {mode}")
                }
                "bounce" | "recover" | "recover2" => {
                    assert_eq!(g.object_view(id).zone, Zone::Hand, "{name} {mode}")
                }
                "exile" => assert_eq!(g.object_view(id).zone, Zone::Exile),
                "d1" | "team_damage" => assert_eq!(g.object_view(id).damage, 1),
                "d2" => assert_eq!(g.object_view(id).damage, 2),
                "d3" => assert_eq!(g.object_view(id).damage, 3),
                "d4" => assert_eq!(g.object_view(id).damage, 4),
                "drain" => {
                    assert_eq!(g.object_view(id).damage, 1);
                    assert_eq!(g.state.players[0].life, 21);
                }
                "haste" => assert!(g.keywords(id).contains(Keywords::HASTE)),
                "first" => assert!(g.keywords(id).contains(Keywords::FIRST_STRIKE)),
                "tap" => assert!(g.object_view(id).tapped),
                "team_power" | "2/0" => assert_eq!(stats(&g, id), (5, 3)),
                "team_toughness" => assert_eq!(stats(&g, id), (3, 5)),
                "1/2" => assert_eq!(stats(&g, id), (4, 5)),
                "2/2" => assert_eq!(stats(&g, id), (5, 5)),
                "-1/-1" => assert_eq!(stats(&g, id), (2, 2)),
                _ => unreachable!(),
            }
        }
    }
}
