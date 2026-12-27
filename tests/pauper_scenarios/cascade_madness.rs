use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;

use super::keywords::pass_pair;
use crate::flows::{apply_raw_and_index, tokens};
#[test]
fn cascade_resolves_the_free_spell_before_the_original() {
    for (name, kind) in [
        ("Captured Sunlight", "life"),
        ("Demonic Dread", "block"),
        ("Deny Reality", "bounce"),
        ("Forceful Denial", "counter"),
        ("Natural Reclamation", "destroy"),
        ("Violent Outburst", "boost"),
    ] {
        let mut g = scenario(P);
        let spell = put(&mut g, P, name, Zone::Hand);
        let small = put(&mut g, P, "Grizzly Bears", Zone::Library);
        let land = put(&mut g, P, "Island", Zone::Library);
        let victim = put(&mut g, P.other(), "Ornithopter", Zone::Battlefield);
        let subject = put(&mut g, P, "Hill Giant", Zone::Hand);
        let target = match kind {
            "counter" => {
                cast(&mut g, subject, None);
                Some(Target::Spell(subject))
            }
            "block" | "destroy" | "bounce" => Some(Target::Card(victim)),
            _ => None,
        };
        cast(&mut g, spell, target);
        pass_pair(&mut g);
        assert_eq!(g.object_view(spell).zone, Zone::Stack, "{name}");
        assert_eq!(g.object_view(small).zone, Zone::Exile, "{name}");
        let object = g.object_ref(small);
        apply_raw_and_index(
            &mut g,
            Action::CastExiledDuringResolution {
                object,
                face: CastFace::Normal,
            },
        );
        if g.legal_actions()
            .iter()
            .any(|a| matches!(a, Action::PayCosts { .. }))
        {
            pay(&mut g);
        }
        if g.legal_actions().contains(&Action::FinishResolutionCasts) {
            act(&mut g, Action::FinishResolutionCasts);
        }
        settle(&mut g);
        assert_eq!(g.object_view(land).zone, Zone::Library);
        assert!(g.on_battlefield(small));
        match kind {
            "life" => assert_eq!(g.state.players[0].life, 24),
            "bounce" => assert_eq!(g.object_view(victim).zone, Zone::Hand),
            "destroy" => assert_eq!(g.object_view(victim).zone, Zone::Graveyard),
            "counter" => assert_eq!(g.object_view(subject).zone, Zone::Graveyard),
            "boost" => assert_eq!(stats(&g, small), (3, 2)),
            "block" => {
                g.state.objects[small as usize].summoning_sick = false;
                crate::flows::attack(&mut g, small);
                crate::flows::advance(&mut g, |g| g.state.pending == Pending::Blockers);
                reject(
                    &mut g,
                    Action::Block {
                        blocker: victim,
                        attacker: small,
                    },
                );
            }
            _ => unreachable!(),
        }
    }
}
#[test]
fn madness_uses_the_discounted_price_with_live_targets() {
    for (name, payment, kind) in [
        ("Fiery Temper", [0, 0, 0, 1, 0, 0], "face"),
        ("Alms of the Vein", [0, 0, 1, 0, 0, 0], "drain"),
        ("Circular Logic", [0, 1, 0, 0, 0, 0], "counter"),
        ("Dark Withering", [0, 0, 1, 0, 0, 0], "kill"),
        ("Alchemist's Greeting", [0, 0, 0, 1, 0, 1], "burn"),
        ("Call to the Netherworld", [0, 0, 0, 0, 0, 0], "recover"),
        ("Frantic Purification", [1, 0, 0, 0, 0, 0], "enchantment"),
        ("Gisa's Bidding", [0, 0, 1, 0, 0, 2], "zombies"),
        ("Ichor Slick", [0, 0, 1, 0, 0, 3], "shrink"),
        ("Just the Wind", [0, 1, 0, 0, 0, 0], "bounce"),
        ("Murderous Compulsion", [0, 0, 1, 0, 0, 1], "tapped"),
        ("Psychotic Haze", [0, 0, 1, 0, 0, 1], "all"),
        ("Terminal Agony", [0, 0, 1, 1, 0, 0], "kill"),
    ] {
        let mut g = scenario(P);
        let spell = put(&mut g, P, "Seize the Spoils", Zone::Hand);
        let source = put(&mut g, P, name, Zone::Hand);
        let victim = put(&mut g, P.other(), "Shivan Dragon", Zone::Battlefield);
        g.state.objects[victim as usize].tapped = kind == "tapped";
        let grave = put(&mut g, P, "Bloodghast", Zone::Graveyard);
        let aura = put(&mut g, P.other(), "Glorious Anthem", Zone::Battlefield);
        act(&mut g, Action::AnnounceCast { card: spell });
        let object = g.object_ref(source);
        act(&mut g, Action::ChooseAdditionalCost { object });
        pay(&mut g);
        assert_eq!(g.object_view(source).zone, Zone::Exile, "{name}");
        g.state.players[0].mana = payment;
        pass_pair(&mut g);
        let object = g.object_ref(source);
        act(
            &mut g,
            Action::CastExiledDuringResolution {
                object,
                face: CastFace::Normal,
            },
        );
        let target = match kind {
            "face" | "drain" => Some(Target::Player(P.other())),
            "counter" => Some(Target::Spell(spell)),
            "recover" => Some(Target::Card(grave)),
            "enchantment" => Some(Target::Card(aura)),
            "all" | "zombies" => None,
            _ => Some(Target::Card(victim)),
        };
        if let Some(target) = target {
            act(&mut g, Action::ChooseTarget { target });
        }
        if g.legal_actions().contains(&Action::FinishTargets) {
            act(&mut g, Action::FinishTargets);
        }
        act(&mut g, Action::PayCosts { payment });
        if g.legal_actions().contains(&Action::FinishResolutionCasts) {
            act(&mut g, Action::FinishResolutionCasts);
        }
        assert_eq!(
            g.state.stack.last().unwrap().cast.unwrap().method,
            CastMethod::Madness
        );
        if kind == "counter" {
            pass_pair(&mut g);
            if g.legal_actions().contains(&Action::DeclineResolutionMana) {
                act(&mut g, Action::DeclineResolutionMana);
            }
        }
        settle(&mut g);
        assert_eq!(
            g.state.players[0].cards_drawn_this_turn,
            if kind == "counter" { 0 } else { 2 },
            "{name}"
        );
        match kind {
            "face" | "drain" => {
                assert_eq!(g.state.players[1].life, 17);
                assert_eq!(
                    g.state.players[0].life,
                    if kind == "drain" { 23 } else { 20 }
                );
            }
            "kill" | "tapped" => assert_eq!(g.object_view(victim).zone, Zone::Graveyard),
            "enchantment" => assert_eq!(g.object_view(aura).zone, Zone::Graveyard),
            "recover" => assert_eq!(g.object_view(grave).zone, Zone::Hand),
            "burn" => assert_eq!(g.object_view(victim).damage, 4),
            "shrink" => assert_eq!(stats(&g, victim), (3, 3)),
            "all" => {
                assert_eq!(g.object_view(victim).damage, 1);
                assert_eq!(g.state.players[0].life, 19);
                assert_eq!(g.state.players[1].life, 19);
            }
            "zombies" => assert_eq!(tokens(&g, P, Card::from_catalogue_id(5258)).len(), 2),
            "bounce" => assert_eq!(g.object_view(victim).zone, Zone::Hand),
            "counter" => assert_eq!(g.object_view(spell).zone, Zone::Graveyard),
            _ => unreachable!(),
        }
    }
}
