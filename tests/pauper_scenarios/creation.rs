use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;

use crate::flows::tokens;
#[test]
fn tokens_and_secondary_effects_resolve() {
    #[rustfmt::skip]
    let cases=[
("Call of the Conclave",11421,1,"",false),
("Call to the Feast",5575,3,"",false),
("Chatter of the Squirrel",5304,1,"",true),
("Acorn Harvest",5304,2,"",true),
("Elephant Ambush",5301,1,"",true),
("Flurry of Horns",15263,2,"",false),
("Hard Evidence",15264,1,"clue",false),
("Hive Stirrings",5295,2,"",false),
("Hordeling Outburst",5324,3,"",false),
("Join the Ranks",15265,2,"",false),
("Late to Dinner",5246,1,"reanimate",false),
("Master's Call",15266,2,"",false),
("Moan of the Unhallowed",5258,2,"",true),
("Ojutai's Summons",15267,1,"",false),
("Queen's Commission",5575,2,"",false),
("Reap the Seagraf",5258,1,"",true),
("Rise of Eagles",15268,2,"scry",false),
("Scatter the Seeds",6979,3,"",false),
("Shamble Back",5258,1,"exile",false),
("Spectral Reserves",5342,2,"gain",false),
("Sprout",6979,1,"",false),
("Triplicate Spirits",5342,3,"",false),
("Trumpeting Herd",5301,1,"",false),
("Violet Pall",15269,1,"kill",false),
    ];
    for (name, id, count, other, flash) in cases {
        let mut g = scenario(P);
        let subject = put(
            &mut g,
            P,
            "Grizzly Bears",
            if other == "kill" {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            },
        );
        let card = put(&mut g, P, name, Zone::Hand);
        let target =
            matches!(other, "kill" | "exile" | "reanimate").then_some(Target::Card(subject));
        cast(&mut g, card, target);
        super::combat_spells::resolve_scry(&mut g, usize::from(other == "scry"));
        let token = Card::from_catalogue_id(id);
        let made = tokens(&g, P, token);
        assert_eq!(made.len(), count, "{name}");
        assert!(made.iter().all(|&id| !g.object_view(id).tapped));
        match other {
            "kill" => assert_eq!(g.object_view(subject).zone, Zone::Graveyard),
            "reanimate" => assert_eq!(g.object_view(subject).zone, Zone::Battlefield),
            "exile" => {
                assert_eq!(g.object_view(subject).zone, Zone::Exile);
                assert_eq!(g.state.players[0].life, 22);
            }
            "gain" => assert_eq!(g.state.players[0].life, 22),
            "clue" => assert_eq!(tokens(&g, P, Card::from_catalogue_id(5296)).len(), 1),
            _ => {}
        }
        if g.object_view(card)
            .card
            .keywords()
            .contains(Keywords::REBOUND)
        {
            assert_eq!(g.object_view(card).zone, Zone::Exile);
        }
        if flash {
            g.state.players[0].mana = [8; 6];
            assert!(
                g.legal_actions()
                    .contains(&Action::AnnounceFlashback { card }),
                "{name}"
            );
            act(&mut g, Action::AnnounceFlashback { card });
            super::sacrifices::pay_flashback(&mut g, &[]);
            settle(&mut g);
            assert_eq!(tokens(&g, P, token).len(), 2 * count, "{name}");
            assert_eq!(g.object_view(card).zone, Zone::Exile);
            assert_eq!(
                g.state.players[0].life,
                if name == "Acorn Harvest" { 17 } else { 20 }
            );
        }
    }
}
#[test]
fn amass_uses_the_existing_army_when_possible() {
    let mut g = scenario(P);
    let army = Card::from_catalogue_id(15270);
    let bear = put(&mut g, P.other(), "Grizzly Bears", Zone::Battlefield);
    for (name, size) in [
        ("Swarming of Moria", 2),
        ("Mordor Muster", 3),
        ("Deceive the Messenger", 4),
    ] {
        let spell = put(&mut g, P, name, Zone::Hand);
        cast(&mut g, spell, (size == 4).then_some(Target::Card(bear)));
        settle(&mut g);
        let found = tokens(&g, P, army);
        assert_eq!(found.len(), 1, "{name}");
        assert_eq!(stats(&g, found[0]), (size, size), "{name}");
    }
    assert_eq!(stats(&g, bear), (-1, 2));
    assert_eq!(g.state.players[0].life, 19);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
    assert_eq!(tokens(&g, P, crate::flows::TREASURE).len(), 1);
}
