use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;

#[test]
fn counted_effects_look_at_live_objects_in_the_right_zone() {
    #[rustfmt::skip]
    let cases=[
("Peach Garden Oath","Grizzly Bears","mine","",2,0,0,0,4,0,0,false,0,false,false),
("Festival of Trokin","Grizzly Bears","mine","",2,0,0,0,4,0,0,false,0,false,false),
("Folk Medicine","Grizzly Bears","mine","",2,0,0,0,2,0,0,false,0,false,false),
("Airborne Aid","Storm Crow","both","",2,0,0,0,0,0,2,false,0,false,false),
("Battle Hymn","Grizzly Bears","mine","R",2,0,0,0,0,0,0,false,0,false,false),
("Bountiful Harvest","Forest","mine","",2,0,0,0,2,0,0,false,0,false,false),
("Joyous Respite","Forest","mine","",2,0,0,0,2,0,0,false,0,false,false),
("Brightstone Ritual","Raging Goblin","both","R",2,0,0,0,0,0,0,false,0,false,false),
("Chorus of Might","Grizzly Bears","mine","",2,2,2,0,0,0,0,false,0,true,false),
("Confront the Unknown","Forest","mine","",2,1,1,0,0,0,0,false,0,true,false),
("Congregate","Grizzly Bears","both","",2,0,0,0,0,6,0,false,0,true,true),
("Drag Down","Forest","mine","",2,-1,-1,0,0,0,0,false,0,true,false),
("Drown in Filth","Forest","mine","",2,-4,-4,0,0,0,0,false,4,true,false),
("Dreadwaters","Forest","mine","",2,0,0,0,0,0,0,false,2,true,true),
("Earth Tremor","Forest","mine","",2,0,0,2,0,0,0,false,0,true,false),
("Fists of Flame","Forest","mine","",2,1,0,0,0,0,1,false,0,true,false),
("Fruition","Forest","both","",2,0,0,0,2,0,0,false,0,false,false),
("Goblin War Strike","Raging Goblin","mine","",2,0,0,0,0,-2,0,false,0,true,true),
("Harsh Sustenance","Grizzly Bears","mine","",2,0,0,2,2,0,0,false,0,true,false),
("Hunger of the Nim","Bone Saw","mine","",2,2,0,0,0,0,0,false,0,true,false),
("Ire of Kaminari","Reach Through Mists","grave","",2,0,0,2,0,0,0,false,0,true,false),
("Irradiate","Bone Saw","mine","",2,-2,-2,0,0,0,0,false,0,true,false),
("Mana Geyser","Forest","tapped","R",2,0,0,0,0,0,0,false,0,false,false),
("Massive Raid","Grizzly Bears","mine","",2,0,0,2,0,0,0,false,0,true,false),
("Mob Justice","Grizzly Bears","mine","",2,0,0,0,0,-2,0,false,0,true,true),
("Outnumber","Grizzly Bears","mine","",2,0,0,2,0,0,0,false,0,true,false),
("Ultimate Alliance","Grizzly Bears","mine","",2,0,0,2,0,0,0,false,0,true,false),
("Ribbons of the Reikai","Wandering Ones","mine","",2,0,0,0,0,0,2,false,0,false,false),
("Rockslide Ambush","Mountain","mine","",2,0,0,2,0,0,0,false,0,true,false),
("Spitting Earth","Mountain","mine","",2,0,0,2,0,0,0,false,0,true,false),
("Seismic Strike","Mountain","mine","",2,0,0,2,0,0,0,false,0,true,false),
("Songs of the Damned","Grizzly Bears","grave","B",2,0,0,0,0,0,0,false,0,false,false),
("Spire Barrage","Mountain","mine","",2,0,0,2,0,0,0,false,0,true,false),
("Spiraling Embers","Forest","hand","",2,0,0,2,0,0,0,false,0,true,false),
("Stensia Banquet","Bloodghast","mine","",2,0,0,0,0,-2,1,false,0,true,true),
("Tendrils of Corruption","Swamp","mine","",2,0,0,2,2,0,0,false,0,true,false),
("Tidy Conclusion","Bone Saw","mine","",2,0,0,0,2,0,0,true,0,true,false),
("Torrent of Fire","Hill Giant","mine","",2,0,0,4,0,0,0,false,0,true,false),
("Welding Sparks","Bone Saw","mine","",2,0,0,5,0,0,0,false,0,true,false),
("Aspect of Hydra","Grizzly Bears","mine","",2,2,2,0,0,0,0,false,0,true,false),
    ];
    for (
        name,
        fixture,
        side,
        mana,
        count,
        p,
        t,
        damage,
        life,
        their,
        draw,
        destroy,
        mill,
        targeted,
        player,
    ) in cases
    {
        let mut g = scenario(P);
        for i in 0..count {
            let owner = if side == "tapped" || (side == "both" && i == 0) {
                P.other()
            } else {
                P
            };
            let zone = match side {
                "grave" => Zone::Graveyard,
                "hand" => Zone::Hand,
                _ => Zone::Battlefield,
            };
            let id = put(&mut g, owner, fixture, zone);
            g.state.objects[id as usize].tapped = side == "tapped";
        }
        if side == "tapped" {
            put(&mut g, P.other(), "Swamp", Zone::Battlefield);
        }
        let target_name = if name == "Fists of Flame" {
            "Hill Giant"
        } else {
            "Colossal Dreadmaw"
        };
        let id = put(&mut g, P.other(), target_name, Zone::Battlefield);
        let (base_power, base_toughness) = stats(&g, id);
        let card = put(&mut g, P, name, Zone::Hand);
        let target = if player {
            Target::Player(P.other())
        } else {
            Target::Card(id)
        };
        cast(&mut g, card, targeted.then_some(target));
        let mut pool = g.state.players[0].mana;
        settle(&mut g);
        if mana == "R" {
            pool[3] += 2;
        } else if mana == "B" {
            pool[2] += 2;
        }
        assert_eq!(g.state.players[0].mana, pool, "{name}");
        assert_eq!(g.state.players[0].life, 20 + life, "{name}");
        assert_eq!(g.state.players[1].life, 20 + their, "{name}");
        assert_eq!(g.state.players[0].cards_drawn_this_turn, draw, "{name}");
        if mill > 0 {
            assert_eq!(
                g.state.players[usize::from(player)].library.len(),
                8 - mill,
                "{name}"
            );
        }
        if destroy {
            assert_eq!(g.object_view(id).zone, Zone::Graveyard, "{name}");
        } else {
            assert_eq!(
                stats(&g, id),
                (base_power + p, base_toughness + t),
                "{name}"
            );
            if name == "Fists of Flame" {
                assert!(g.keywords(id).contains(Keywords::TRAMPLE));
            }
            assert_eq!(g.object_view(id).damage, damage, "{name}");
        }
        if name == "Confront the Unknown" {
            assert_eq!(
                crate::flows::tokens(&g, P, Card::from_catalogue_id(5296)).len(),
                1
            );
        }
    }
}
