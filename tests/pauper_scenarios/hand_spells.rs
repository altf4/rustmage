//! Pauper hand choices, temporary activation grants, modal recovery and discard.
use super::keywords::{pass_pair, triggered};
use crate::flows::{apply_raw_and_index, choose_targets, choose_when_ready, tokens};
use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const Q: Player = Player::P1;

#[test]
fn reveal_the_whole_hand_then_discard_only_an_eligible_card() {
    for name in [
        "Brainbite",
        "Coercion",
        "Tourach's Canticle",
        "Distress",
        "The Torment of Gollum",
        "Splitting Headache",
    ] {
        let mut g = scenario(P);
        let card = put(&mut g, P, name, Zone::Hand);
        let land = put(&mut g, Q, "Forest", Zone::Hand);
        let spell = put(&mut g, Q, "Shock", Zone::Hand);
        let unit = put(&mut g, Q, "Bear Cub", Zone::Hand);
        assert!(
            g.observe(P)
                .objects
                .iter()
                .all(|v| ![land, spell, unit].contains(&v.id))
        );
        act(&mut g, Action::AnnounceCast { card });
        if name == "Splitting Headache" {
            let mut first = g.clone();
            act(&mut first, Action::ChooseMode { mode: 0 });
            choose_targets(&mut first, &[Target::Player(Q)]);
            pay(&mut first);
            pass_pair(&mut first);
            assert_eq!(first.actor(), Some(Q));
            for chosen in [land, unit] {
                act(&mut first, Action::Discard { card: chosen });
            }
            settle(&mut first);
            assert_eq!(first.hand_count(Q), 1);
            assert_eq!(first.object_view(spell).zone, Zone::Hand);
            act(&mut g, Action::ChooseMode { mode: 1 });
        }
        let self_target = Action::ChooseTarget {
            target: Target::Player(P),
        };
        if matches!(name, "Distress" | "Splitting Headache") {
            assert!(g.legal_actions().contains(&self_target));
        } else {
            reject(&mut g, self_target);
        }
        choose_targets(&mut g, &[Target::Player(Q)]);
        pay(&mut g);
        pass_pair(&mut g);
        assert_eq!(g.actor(), Some(P));
        for revealed in [unit, spell, land] {
            assert!(g.observe(P).objects.iter().any(|o| o.id == revealed));
        }
        let nonland = matches!(name, "Distress" | "The Torment of Gollum");
        if nonland {
            let object = g.object_ref(land);
            reject(&mut g, Action::ChooseRevealedDiscard { object });
        }
        let chosen = if nonland { spell } else { land };
        let object = g.object_ref(chosen);
        apply_raw_and_index(&mut g, Action::ChooseRevealedDiscard { object });
        settle(&mut g);
        assert_eq!(g.object_view(chosen).zone, Zone::Graveyard);
        assert_eq!(
            g.hand_count(Q),
            if name == "Tourach's Canticle" { 1 } else { 2 }
        );
        assert_eq!(g.hand_count(P), usize::from(name == "Brainbite"));
        if name == "The Torment of Gollum" {
            let army = tokens(&g, P, Card::from_catalogue_id(15270));
            assert_eq!(army.len(), 1);
            assert_eq!(stats(&g, army[0]), (2, 2));
            assert!(g.has_subtype(army[0], "Orc"));
        }
    }
}

fn choose_hand(g: &Game, card: CardId) -> Action {
    Action::ChooseHandCard {
        object: Some(g.object_ref(card)),
    }
}
#[test]
fn revealed_hand_choices_distinguish_creature_discard_and_nonland_exile() {
    for name in ["Ostracize", "Castigate"] {
        let mut g = scenario(P);
        let spell = put(&mut g, P, name, Zone::Hand);
        let land = put(&mut g, Q, "Forest", Zone::Hand);
        let mut empty = g.clone();
        cast(&mut empty, spell, Some(Target::Player(Q)));
        settle(&mut empty);
        assert_eq!(empty.object_view(land).zone, Zone::Hand);
        let unit = put(&mut g, Q, "Bear Cub", Zone::Hand);
        let instant = put(&mut g, Q, "Shock", Zone::Hand);
        cast(&mut g, spell, Some(Target::Player(Q)));
        pass_pair(&mut g);
        assert_eq!(g.actor(), Some(P));
        let wrong = choose_hand(&g, land);
        reject(&mut g, wrong);
        let exile = name == "Castigate";
        if !exile {
            let wrong = choose_hand(&g, instant);
            reject(&mut g, wrong);
        }
        let pick = if exile { instant } else { unit };
        let choice = choose_hand(&g, pick);
        apply_raw_and_index(&mut g, choice);
        settle(&mut g);
        assert_eq!(
            g.object_view(pick).zone,
            if exile { Zone::Exile } else { Zone::Graveyard }
        );
        assert_eq!(g.hand_count(Q), 2);
    }
}
#[test]
fn mires_toll_reveals_only_the_victims_chosen_subset() {
    let mut g = scenario(P);
    let spell = put(&mut g, P, "Mire's Toll", Zone::Hand);
    for _ in 0..2 {
        put(&mut g, P, "Swamp", Zone::Battlefield);
    }
    put(&mut g, Q, "Swamp", Zone::Battlefield);
    let one = put(&mut g, Q, "Forest", Zone::Hand);
    let two = put(&mut g, Q, "Island", Zone::Hand);
    let hidden = put(&mut g, Q, "Mountain", Zone::Hand);
    cast(&mut g, spell, Some(Target::Player(Q)));
    pass_pair(&mut g);
    assert_eq!(g.actor(), Some(Q));
    assert!(g.observe(P).hand_choice.is_none());
    assert_eq!(g.observe(Q).hand_choice.unwrap().required, 2);
    for card in [one, two] {
        let action = choose_hand(&g, card);
        apply_raw_and_index(&mut g, action);
    }
    assert_eq!(g.actor(), Some(P));
    assert!(g.observe(P).objects.iter().all(|v| v.id != hidden));
    let wrong = choose_hand(&g, hidden);
    reject(&mut g, wrong);
    let choice = choose_hand(&g, two);
    apply_raw_and_index(&mut g, choice);
    settle(&mut g);
    assert_eq!(g.object_view(one).zone, Zone::Hand);
    assert_eq!(g.object_view(two).zone, Zone::Graveyard);
    assert_eq!(g.object_view(hidden).zone, Zone::Hand);
}
#[test]
fn flay_offers_the_target_payment_only_after_the_first_random_discard() {
    let mut g = scenario(P);
    let spell = put(&mut g, P, "Flay", Zone::Hand);
    for name in ["Forest", "Shock", "Hill Giant"] {
        put(&mut g, Q, name, Zone::Hand);
    }
    cast(&mut g, spell, Some(Target::Player(Q)));
    pass_pair(&mut g);
    assert_eq!(g.hand_count(Q), 2);
    assert_eq!(g.actor(), Some(Q));
    let mut decline = g.clone();
    apply_raw_and_index(&mut decline, Action::DeclineResolutionMana);
    settle(&mut decline);
    assert_eq!(decline.hand_count(Q), 1);
    apply_raw_and_index(
        &mut g,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 0, 1],
        },
    );
    settle(&mut g);
    assert_eq!(g.hand_count(Q), 2);
}
#[test]
fn mind_burst_counts_both_graveyards_at_resolution() {
    let mut g = scenario(P);
    for _ in 0..4 {
        put(&mut g, Q, "Island", Zone::Hand);
    }
    put(&mut g, P, "Mind Burst", Zone::Graveyard);
    let other = put(&mut g, Q, "Mind Burst", Zone::Graveyard);
    let card = put(&mut g, P, "Mind Burst", Zone::Hand);
    cast(&mut g, card, Some(Target::Player(Q)));
    let mut without = g.clone();
    without.move_object(other, Zone::Exile);
    triggered(&mut without, &[]);
    assert_eq!(without.hand_count(Q), 2);
    triggered(&mut g, &[]);
    assert_eq!(g.hand_count(Q), 1);
}
#[test]
fn heartless_pillage_rewards_an_attack_in_the_same_turn() {
    for attack in [false, true] {
        let mut g = scenario(P);
        let ally = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let spell = put(&mut g, P, "Heartless Pillage", Zone::Hand);
        for _ in 0..3 {
            put(&mut g, Q, "Swamp", Zone::Hand);
        }
        if attack {
            crate::flows::attack(&mut g, ally);
            crate::flows::advance(&mut g, |g| g.state.step == Step::Main2);
            g.state.players[0].mana = [0, 0, 1, 0, 0, 2];
        }
        cast(&mut g, spell, Some(Target::Player(Q)));
        triggered(&mut g, &[]);
        assert_eq!(g.hand_count(Q), 1);
        assert_eq!(
            tokens(&g, P, crate::flows::TREASURE).len(),
            usize::from(attack)
        );
    }
}
#[test]
fn grave_exchange_keeps_the_sacrifice_if_the_card_leaves_the_graveyard() {
    for lost in [true, false] {
        let mut g = scenario(P);
        let own = put(&mut g, P, "Squire", Zone::Graveyard);
        let unit = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        let survivor = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        let spell = put(&mut g, P, "Grave Exchange", Zone::Hand);
        announce(&mut g, spell, &[Target::Card(own), Target::Player(Q)]);
        if lost {
            g.move_object(own, Zone::Exile);
        }
        pass_pair(&mut g);
        assert_eq!(g.actor(), Some(Q));
        let object = g.object_ref(unit);
        apply_raw_and_index(&mut g, Action::Sacrifice { object });
        settle(&mut g);
        assert!(g.on_battlefield(survivor));
        assert_eq!(g.object_view(unit).zone, Zone::Graveyard);
        assert_eq!(
            g.object_view(own).zone,
            if lost { Zone::Exile } else { Zone::Hand }
        );
    }
}
#[test]
fn recovery_modes_can_return_one_or_both_cards() {
    for (name, object) in [
        ("Grim Discovery", "Forest"),
        ("Remember the Fallen", "Manalith"),
    ] {
        for mode in [0, 1, 2] {
            let mut g = scenario(P);
            let unit = put(&mut g, P, "Bear Cub", Zone::Graveyard);
            let second = put(&mut g, P, object, Zone::Graveyard);
            let spell = put(&mut g, P, name, Zone::Hand);
            let targets = [Target::Card(unit), Target::Card(second)];
            crate::flows::spree(
                &mut g,
                spell,
                mode,
                match mode {
                    0 => &targets[..1],
                    1 => &targets[1..],
                    _ => &targets,
                },
            );
            settle(&mut g);
            assert_eq!(
                g.object_view(unit).zone,
                if mode == 1 {
                    Zone::Graveyard
                } else {
                    Zone::Hand
                }
            );
            assert_eq!(
                g.object_view(second).zone,
                if mode == 0 {
                    Zone::Graveyard
                } else {
                    Zone::Hand
                }
            );
        }
    }
}
#[test]
fn a_temporary_tap_ability_can_return_nonlands_only() {
    for name in ["Banishing Knack", "Retraction Helix"] {
        let mut g = scenario(P);
        let unit = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let land = put(&mut g, Q, "Forest", Zone::Battlefield);
        let nonland = put(&mut g, Q, "Manalith", Zone::Battlefield);
        super::permanents::resolve_on(&mut g, name, unit);
        let action = g
            .legal_actions()
            .into_iter()
            .find(|a| matches!(a,Action::AnnounceSelfGrantedAbility{source,..}if source.card==unit))
            .unwrap();
        let mut expired = g.clone();
        expired.finish_cleanup();
        expired.finish_cleanup();
        assert!(!expired.legal_actions().contains(&action));
        apply_raw_and_index(&mut g, action);
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(land),
            },
        );
        choose_targets(&mut g, &[Target::Card(nonland)]);
        if matches!(g.state.pending, Pending::PayCosts { .. }) {
            pay(&mut g);
        }
        assert!(g.object_view(unit).tapped);
        settle(&mut g);
        assert_eq!(g.object_view(nonland).zone, Zone::Hand);
    }
}
#[test]
fn ferocious_is_checked_after_the_creature_returns() {
    let mut g = scenario(P);
    let big = put(&mut g, P, "Shivan Dragon", Zone::Battlefield);
    let small = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let discard = put(&mut g, P, "Forest", Zone::Hand);
    let spell = put(&mut g, P, "Force Away", Zone::Hand);
    let mut lost = g.clone();
    cast(&mut lost, spell, Some(Target::Card(big)));
    settle(&mut lost);
    assert_eq!(lost.object_view(big).zone, Zone::Hand);
    assert_eq!(lost.state.players[0].cards_drawn_this_turn, 0);
    cast(&mut g, spell, Some(Target::Card(small)));
    pass_pair(&mut g);
    assert_eq!(g.object_view(small).zone, Zone::Hand);
    let mut no = g.clone();
    act(&mut no, Action::ChooseOptional { accept: false });
    settle(&mut no);
    assert_eq!(no.state.players[0].cards_drawn_this_turn, 0);
    act(&mut g, Action::ChooseOptional { accept: true });
    act(&mut g, Action::Discard { card: discard });
    settle(&mut g);
    assert_eq!(g.object_view(discard).zone, Zone::Graveyard);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
}
#[test]
fn recalibrate_checks_the_casters_discard_history() {
    for cycled in [true, false] {
        let mut g = scenario(P);
        let target = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        if cycled {
            let cycle = put(&mut g, P, "Lull", Zone::Hand);
            super::keywords::pay_activation(&mut g, cycle, 0, [0, 0, 0, 0, 0, 2], None);
            settle(&mut g);
            g.state.players[0].mana = [0, 1, 0, 0, 0, 1];
        }
        let before = g.hand_count(P);
        super::permanents::resolve_on(&mut g, "Recalibrate", target);
        assert_eq!(g.object_view(target).zone, Zone::Hand);
        assert_eq!(g.hand_count(P), before + usize::from(cycled));
    }
}
#[test]
fn statute_of_denial_loots_only_with_a_blue_creature() {
    for blue in [false, true] {
        let mut g = scenario(P);
        put(
            &mut g,
            P,
            if blue { "Air Elemental" } else { "Bear Cub" },
            Zone::Battlefield,
        );
        put(&mut g, Q, "Air Elemental", Zone::Battlefield);
        let discard = put(&mut g, P, "Island", Zone::Hand);
        let target = put(&mut g, P, "Shock", Zone::Hand);
        let spell = put(&mut g, P, "Statute of Denial", Zone::Hand);
        cast(&mut g, target, Some(Target::Player(Q)));
        cast(&mut g, spell, Some(Target::Spell(target)));
        if blue {
            choose_when_ready(&mut g, Action::Discard { card: discard });
        }
        settle(&mut g);
        assert_eq!(g.object_view(target).zone, Zone::Graveyard);
        assert_eq!(g.state.players[1].life, 20);
        assert_eq!(g.state.players[0].cards_drawn_this_turn, u64::from(blue));
        assert_eq!(
            g.object_view(discard).zone,
            if blue { Zone::Graveyard } else { Zone::Hand }
        );
    }
}
#[test]
fn swell_of_growth_offers_a_land_without_spending_a_land_play() {
    let mut g = scenario(P);
    let land = put(&mut g, P, "Forest", Zone::Hand);
    let other = put(&mut g, P, "Bear Cub", Zone::Hand);
    let unit = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let spell = put(&mut g, P, "Swell of Growth", Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(unit)));
    pass_pair(&mut g);
    assert_eq!(stats(&g, unit), (4, 4));
    let wrong = g.object_ref(other);
    reject(&mut g, Action::PutHandLand { object: wrong });
    let mut declined = g.clone();
    act(&mut declined, Action::DeclineHandEntry);
    settle(&mut declined);
    assert_eq!(declined.object_view(land).zone, Zone::Hand);
    let object = g.object_ref(land);
    apply_raw_and_index(&mut g, Action::PutHandLand { object });
    settle(&mut g);
    assert!(g.on_battlefield(land));
    assert!(!g.state.land_played && !g.object_view(land).tapped);
    g.finish_cleanup();
    assert_eq!(stats(&g, unit), (2, 2));
}
