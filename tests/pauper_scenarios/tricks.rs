use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;

use super::combat_spells::{play, resolve_scry};
use crate::flows::{advance, attack, cast_x, tokens};
#[test]
fn temporary_changes_counters_and_combat_restrictions() {
    #[rustfmt::skip]
    let cases=[
("Aerial Maneuver","Hill Giant",4,4,Keywords::FLYING.union(Keywords::FIRST_STRIKE),"","",false,0,0,0,0,1,0,0),
("Daring Leap","Hill Giant",4,4,Keywords::FLYING.union(Keywords::FIRST_STRIKE),"","",false,0,0,0,0,1,0,0),
("Guided Strike","Hill Giant",4,3,Keywords::FIRST_STRIKE,"","",true,0,0,0,0,1,0,0),
("Alarum","Hill Giant",4,6,Keywords::NONE,"","",false,-1,0,0,0,1,0,0),
("Artful Maneuver","Hill Giant",5,5,Keywords::NONE,"","",false,0,0,0,0,1,0,0),
("Prey's Vengeance","Hill Giant",5,5,Keywords::NONE,"","",false,0,0,0,0,1,0,0),
("Artful Dodge","Hill Giant",3,3,Keywords::CANT_BE_BLOCKED,"evade","",false,0,0,0,0,1,0,0),
("About Face","Goblin Piker",1,2,Keywords::NONE,"switch","",false,0,0,0,0,1,0,0),
("Transmutation","Goblin Piker",1,2,Keywords::NONE,"switch","",false,0,0,0,0,1,0,0),
("Inside Out","Goblin Piker",1,2,Keywords::NONE,"switch","",true,0,0,0,0,1,0,0),
("Battlegrowth","Hill Giant",4,4,Keywords::NONE,"","",false,0,1,0,0,1,0,0),
("Burning Cloak","Hill Giant",5,3,Keywords::NONE,"","",false,0,0,0,2,1,0,0),
("Burst of Energy","Hill Giant",3,3,Keywords::NONE,"","",false,-1,0,0,0,1,0,0),
("Burst of Strength","Hill Giant",4,4,Keywords::NONE,"","",false,-1,1,0,0,1,0,0),
("Cerulean Wisps","Hill Giant",3,3,Keywords::NONE,"","",true,-1,0,2,0,1,0,0),
("Constricting Tendrils","Hill Giant",0,3,Keywords::NONE,"","",false,0,0,0,0,1,0,0),
("Crimson Wisps","Hill Giant",3,3,Keywords::HASTE,"","",true,0,0,8,0,1,0,0),
("Cryogenic Stasis","Hill Giant",3,3,Keywords::NONE,"stun","",true,1,0,0,0,1,0,0),
("Death Wind","Hill Giant",1,1,Keywords::NONE,"","X",false,0,0,0,0,1,0,0),
("Defile","Hill Giant",1,1,Keywords::NONE,"","Swamp",false,0,0,0,0,1,0,0),
("Defy Gravity","Hill Giant",3,3,Keywords::FLYING,"","",false,0,0,0,0,1,0,0),
("Diminish","Hill Giant",1,1,Keywords::NONE,"base","",false,0,0,0,0,1,0,0),
("Distemper of the Blood","Hill Giant",5,5,Keywords::TRAMPLE,"","",false,0,0,0,0,1,0,0),
("Distortion Strike","Hill Giant",4,3,Keywords::CANT_BE_BLOCKED,"evade","",false,0,0,0,0,1,0,0),
("Djeru's Renunciation","Hill Giant",3,3,Keywords::NONE,"","",false,1,0,0,0,2,0,0),
("Downpour","Hill Giant",3,3,Keywords::NONE,"","",false,1,0,0,0,3,0,0),
("Terashi's Cry","Hill Giant",3,3,Keywords::NONE,"","",false,1,0,0,0,3,0,0),
("Dragonscale Boon","Hill Giant",5,5,Keywords::NONE,"","",false,-1,2,0,0,1,0,0),
("Soldier On","Hill Giant",5,5,Keywords::NONE,"","",false,-1,2,0,0,1,0,0),
("Expose Evil","Hill Giant",3,3,Keywords::NONE,"clue","",false,1,0,0,0,2,0,5296),
("Feeling of Dread","Hill Giant",3,3,Keywords::NONE,"","",false,1,0,0,0,2,0,0),
("Hearts on Fire","Hill Giant",5,4,Keywords::NONE,"","",false,0,0,0,0,2,0,0),
("Hithlain Knots","Hill Giant",3,3,Keywords::NONE,"","",true,1,0,0,0,1,1,0),
("Jace's Scrutiny","Hill Giant",-1,3,Keywords::NONE,"clue","",false,0,0,0,0,1,0,5296),
("Lead Astray","Hill Giant",3,3,Keywords::NONE,"","",false,1,0,0,0,2,0,0),
("Mugging","Hill Giant",3,3,Keywords::CANT_BLOCK,"block","",false,0,0,0,2,1,0,0),
("Niveous Wisps","Hill Giant",3,3,Keywords::NONE,"","",true,1,0,1,0,1,0,0),
("Panic Attack","Hill Giant",3,3,Keywords::CANT_BLOCK,"block","",false,0,0,0,0,3,0,0),
("Unearthly Blizzard","Hill Giant",3,3,Keywords::CANT_BLOCK,"block","",false,0,0,0,0,3,0,0),
("Reckless Charge","Hill Giant",6,3,Keywords::HASTE,"","",false,0,0,0,0,1,0,0),
("Refocus","Hill Giant",3,3,Keywords::NONE,"","",true,-1,0,0,0,1,0,0),
("Renegade Tactics","Hill Giant",3,3,Keywords::CANT_BLOCK,"block","",true,0,0,0,0,1,0,0),
("Stun","Hill Giant",3,3,Keywords::CANT_BLOCK,"block","",true,0,0,0,0,1,0,0),
("Repel the Darkness","Hill Giant",3,3,Keywords::NONE,"","",true,1,0,0,0,2,0,0),
("Scar","Hill Giant",2,2,Keywords::NONE,"","",false,0,-1,0,0,1,0,0),
("Second Breakfast","Hill Giant",5,4,Keywords::NONE,"food","",false,0,0,0,0,2,0,5246),
("Shelob's Ambush","Hill Giant",4,5,Keywords::DEATHTOUCH,"food","",false,0,0,0,0,1,0,5246),
("Sick and Tired","Hill Giant",2,2,Keywords::NONE,"","",false,0,0,0,0,2,0,0),
("Singe","Hill Giant",3,3,Keywords::NONE,"","",false,0,0,4,1,1,0,0),
("Sokka's Sword Training","Hill Giant",5,5,Keywords::NONE,"clue","",false,0,0,0,0,1,0,5296),
("Stinging Shot","Shivan Dragon",2,2,Keywords::NONE,"","",false,0,-3,0,0,1,0,0),
("Survive the Night","Hill Giant",4,3,Keywords::INDESTRUCTIBLE,"clue","",false,0,0,0,0,1,0,5296),
("Sylvan Might","Hill Giant",5,5,Keywords::TRAMPLE,"","",false,0,0,0,0,1,0,0),
("Symbiosis","Hill Giant",5,5,Keywords::NONE,"","",false,0,0,0,0,2,0,0),
("Taigam's Strike","Hill Giant",5,3,Keywords::CANT_BE_BLOCKED,"evade","",false,0,0,0,0,1,0,0),
("Tandem Tactics","Hill Giant",4,5,Keywords::NONE,"life","",false,0,0,0,0,2,0,0),
("Thrill of the Hunt","Hill Giant",4,5,Keywords::NONE,"","",false,0,0,0,0,1,0,0),
("Tidal Surge","Hill Giant",3,3,Keywords::NONE,"","",false,1,0,0,0,3,0,0),
("Untamed Might","Hill Giant",5,5,Keywords::NONE,"","X",false,0,0,0,0,1,0,0),
("Viridescent Wisps","Hill Giant",4,3,Keywords::NONE,"","",true,0,0,16,0,1,0,0),
("Virulent Swipe","Hill Giant",5,3,Keywords::DEATHTOUCH,"","",false,0,0,0,0,1,0,0),
("Wild Hunger","Hill Giant",6,4,Keywords::TRAMPLE,"","",false,0,0,0,0,1,0,0),
("Wildsize","Hill Giant",5,5,Keywords::TRAMPLE,"","",true,0,0,0,0,1,0,0),
("Wind Sail","Hill Giant",3,3,Keywords::FLYING,"","",false,0,0,0,0,2,0,0),
("Wing It","Hill Giant",5,5,Keywords::NONE,"fly","",false,0,0,0,0,1,1,0),
("Wirewood Pride","Hill Giant",5,5,Keywords::NONE,"","Elf",false,0,0,0,0,1,0,0),
("Without Weakness","Hill Giant",3,3,Keywords::INDESTRUCTIBLE,"","",false,0,0,0,0,1,0,0),
    ];
    for (
        name,
        fixture,
        power,
        toughness,
        kw,
        effect,
        mode,
        draw,
        tap,
        counter,
        col,
        dmg,
        count,
        scry,
        token,
    ) in cases
    {
        let mut g = scenario(P);
        let source = put(&mut g, P, name, Zone::Hand);
        let owner = if effect == "block" { P.other() } else { P };
        let mut ids = Vec::new();
        for _ in 0..count {
            let id = put(&mut g, owner, fixture, Zone::Battlefield);
            g.state.objects[id as usize].tapped = tap < 0;
            ids.push(id);
        }
        if mode == "Swamp" {
            for _ in 0..2 {
                put(&mut g, P, "Swamp", Zone::Battlefield);
            }
        }
        if mode == "Elf" {
            for player in [P, P.other()] {
                put(&mut g, player, "Llanowar Elves", Zone::Battlefield);
            }
        }
        let before = stats(&g, ids[0]);
        let colors = g.object_view(ids[0]).colors;
        let keys = g.keywords(ids[0]);
        let targets: Vec<_> = ids.iter().copied().map(Target::Card).collect();
        if mode == "X" {
            cast_x(&mut g, source, 2, &targets);
        } else if count == 1 {
            play(&mut g, source, targets[0]);
        } else {
            announce(&mut g, source, &targets);
        }
        resolve_scry(&mut g, scry);
        let persistent = if effect == "fly" {
            keys.union(Keywords::FLYING)
        } else {
            keys
        };
        for &id in &ids {
            assert_eq!(stats(&g, id), (power, toughness), "{name}");
            assert_eq!(g.object_view(id).tapped, tap > 0, "{name}");
            assert_eq!(g.object_view(id).damage, dmg, "{name}");
            assert_eq!(g.keywords(id), persistent.union(kw), "{name}");
            assert_eq!(
                g.object_view(id).colors,
                if col > 0 { col } else { colors },
                "{name}"
            );
            if effect == "stun" {
                assert_eq!(g.state.objects[id as usize].counters.stun, 1);
            }
        }
        assert_eq!(
            g.state.players[0].cards_drawn_this_turn,
            if draw { 1 } else { 0 },
            "{name}"
        );
        if token > 0 {
            assert_eq!(
                tokens(&g, P, Card::from_catalogue_id(token)).len(),
                1,
                "{name}"
            );
        }
        if effect == "life" {
            assert_eq!(g.state.players[0].life, 22);
        }
        if effect == "block" || effect == "evade" {
            let mut combat = g.clone();
            let (attacker, blocker) = if effect == "block" {
                (
                    put(&mut combat, P, "Grizzly Bears", Zone::Battlefield),
                    ids[0],
                )
            } else {
                (
                    ids[0],
                    put(&mut combat, P.other(), "Grizzly Bears", Zone::Battlefield),
                )
            };
            attack(&mut combat, attacker);
            advance(&mut combat, |g| g.state.pending == Pending::Blockers);
            reject(&mut combat, Action::Block { blocker, attacker });
        }
        if g.object_view(source)
            .card
            .keywords()
            .contains(Keywords::REBOUND)
        {
            assert_eq!(g.object_view(source).zone, Zone::Exile, "{name}");
        }
        g.begin_step(Step::Cleanup);
        g.finish_cleanup();
        for id in ids {
            assert_eq!(
                stats(&g, id),
                (before.0 + counter, before.1 + counter),
                "{name}"
            );
            assert_eq!(g.keywords(id), persistent, "{name}");
            assert_eq!(g.object_view(id).colors, colors, "{name}");
        }
    }
}
