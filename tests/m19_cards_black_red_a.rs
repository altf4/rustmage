//! Played M19 black and red combat bodies, targeted spells, and triggers.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn put_cast(game: &mut Game, name: &str, target: Option<Target>) -> CardId {
    let card = put(game, P, name, Zone::Hand);
    cast(game, card, target);
    card
}

fn activate_zero(game: &mut Game, card: CardId, target: Target) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(game, Action::ChooseTarget { target });
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
    settle(game);
}

fn attack(game: &mut Game, card: CardId) {
    game.state.objects[card as usize].summoning_sick = false;
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(game, Action::Attack { card });
    act(game, Action::FinishAttackers);
}

#[test]
fn boggart_brute_and_two_headed_zombie_require_two_blockers() {
    for (name, power) in [("Boggart Brute", 3), ("Two-Headed Zombie", 4)] {
        let mut game = scenario(P);
        let attacker = put_cast(&mut game, name, None);
        let first = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
        let second = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
        settle(&mut game);
        assert_eq!(stats(&game, attacker), (power, 2));
        attack(&mut game, attacker);
        pass_pair(&mut game);
        act(
            &mut game,
            Action::Block {
                blocker: first,
                attacker,
            },
        );
        reject(&mut game, Action::FinishBlockers);
        act(
            &mut game,
            Action::Block {
                blocker: second,
                attacker,
            },
        );
        act(&mut game, Action::FinishBlockers);
    }
}

#[test]
fn havoc_devils_assign_trample_to_the_defending_player() {
    let mut game = scenario(P);
    let attacker = put_cast(&mut game, "Havoc Devils", None);
    let blocker = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    settle(&mut game);
    assert_eq!(stats(&game, attacker), (4, 3));
    assert!(game.keywords(attacker).contains(Keywords::TRAMPLE));
    attack(&mut game, attacker);
    pass_pair(&mut game);
    act(&mut game, Action::Block { blocker, attacker });
    act(&mut game, Action::FinishBlockers);
    pass_pair(&mut game);
    let range = game.damage_assignment_range().unwrap();
    assert_eq!((range.target, range.minimum), (Target::Card(blocker), 2));
    act(
        &mut game,
        Action::AssignDamage {
            target: range.target,
            amount: 2,
        },
    );
    assert_eq!(game.state.players[Q.index()].life, 18);
    assert_eq!(game.object_view(blocker).zone, Zone::Graveyard);
}

#[test]
fn hired_blade_casts_in_response_on_the_opponents_turn() {
    let mut game = scenario(Q);
    let attacker = put(&mut game, Q, "Shock", Zone::Hand);
    let blade = put(&mut game, P, "Hired Blade", Zone::Hand);
    cast(&mut game, attacker, Some(Target::Player(P)));
    act(&mut game, Action::Pass);
    assert_eq!(game.actor(), Some(P));
    cast(&mut game, blade, None);
    settle(&mut game);
    assert_eq!(game.object_view(blade).zone, Zone::Battlefield);
    assert_eq!(stats(&game, blade), (3, 2));
    assert_eq!(game.state.players[P.index()].life, 18);
}

#[test]
fn electrify_and_fiery_finish_hit_only_creatures_with_their_printed_amounts() {
    for (name, amount) in [("Electrify", 4), ("Fiery Finish", 7)] {
        let mut game = scenario(P);
        let creature = put(&mut game, Q, "Colossal Dreadmaw", Zone::Battlefield);
        let card = put(&mut game, P, name, Zone::Hand);
        act(&mut game, Action::AnnounceCast { card });
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Player(Q),
            },
        );
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(creature),
            },
        );
        pay(&mut game);
        settle(&mut game);
        if amount == 4 {
            assert_eq!(game.object_view(creature).damage, amount);
        } else {
            assert_eq!(game.object_view(creature).zone, Zone::Graveyard);
        }
    }
}

#[test]
fn lava_axe_targets_a_player_or_planeswalker_and_deals_five() {
    let mut game = scenario(P);
    let walker = put(&mut game, Q, "Karn, the Great Creator", Zone::Battlefield);
    game.add_counter(walker, CounterKind::Loyalty, 6);
    let creature = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let card = put(&mut game, P, "Lava Axe", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(creature),
        },
    );
    assert!(game.legal_actions().contains(&Action::ChooseTarget {
        target: Target::Player(P)
    }));
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(walker),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 1);
}

#[test]
fn lichs_caress_gains_life_after_a_legal_indestructible_target() {
    let mut game = scenario(P);
    let target = put(&mut game, Q, "Brash Taunter", Zone::Battlefield);
    put_cast(&mut game, "Lich's Caress", Some(Target::Card(target)));
    settle(&mut game);
    assert_eq!(game.object_view(target).zone, Zone::Battlefield);
    assert_eq!(game.state.players[P.index()].life, 23);
}

#[test]
fn smelt_destroys_an_opposing_artifact_only() {
    let mut game = scenario(P);
    let target = put(&mut game, Q, "Candy Trail", Zone::Battlefield);
    let bear = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let card = put(&mut game, P, "Smelt", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(bear),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(target).zone, Zone::Graveyard);
}

#[test]
fn sovereigns_bite_targets_either_player_and_pays_the_caster() {
    for recipient in [P, Q] {
        let mut game = scenario(P);
        put_cast(
            &mut game,
            "Sovereign's Bite",
            Some(Target::Player(recipient)),
        );
        settle(&mut game);
        let losses = game.state.players[recipient.index()].life_lost_this_turn;
        assert_eq!(losses, 3);
        assert_eq!(
            game.state.players[P.index()].life,
            if recipient == P { 20 } else { 23 }
        );
        assert_eq!(
            game.state.players[Q.index()].life,
            if recipient == Q { 17 } else { 20 }
        );
    }
}

#[test]
fn skymarch_bloodletter_and_vampire_sovereign_drain_only_an_opponent() {
    for (name, amount) in [("Skymarch Bloodletter", 1), ("Vampire Sovereign", 3)] {
        let mut game = scenario(P);
        let card = put_cast(&mut game, name, None);
        pass_pair(&mut game);
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Player(P),
            },
        );
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Player(Q),
            },
        );
        settle(&mut game);
        assert!(game.keywords(card).contains(Keywords::FLYING));
        assert_eq!(game.state.players[P.index()].life, 20 + amount);
        assert_eq!(game.state.players[Q.index()].life, 20 - amount);
    }
}

#[test]
fn infectious_horror_loses_opposing_life_before_any_combat_damage() {
    let mut game = scenario(P);
    let horror = put_cast(&mut game, "Infectious Horror", None);
    settle(&mut game);
    attack(&mut game, horror);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 20);
    assert_eq!(game.state.players[Q.index()].life, 18);
    assert_eq!(game.object_view(horror).damage, 0);
}

#[test]
fn tattered_mummy_loses_opposing_life_on_actual_death() {
    let mut game = scenario(P);
    let mummy = put_cast(&mut game, "Tattered Mummy", None);
    settle(&mut game);
    put_cast(&mut game, "Shock", Some(Target::Card(mummy)));
    settle(&mut game);
    assert_eq!(game.object_view(mummy).zone, Zone::Graveyard);
    assert_eq!(game.state.players[Q.index()].life, 18);
}

#[test]
fn stitchers_supplier_mills_three_on_entry_and_three_on_death() {
    let mut game = scenario(P);
    let supplier = put_cast(&mut game, "Stitcher's Supplier", None);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].library.len(), 5);
    put_cast(&mut game, "Shock", Some(Target::Card(supplier)));
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].library.len(), 2);
    assert_eq!(game.state.players[Q.index()].library.len(), 8);
}

#[test]
fn radiating_lightning_damages_the_selected_player_and_their_current_creatures() {
    let mut game = scenario(P);
    let own = put(&mut game, P, "Bear Cub", Zone::Battlefield);
    let other = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let walker = put(&mut game, Q, "Karn, the Great Creator", Zone::Battlefield);
    game.add_counter(walker, CounterKind::Loyalty, 5);
    put_cast(&mut game, "Radiating Lightning", Some(Target::Player(Q)));
    settle(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 17);
    assert_eq!(game.object_view(other).damage, 1);
    assert_eq!(game.object_view(own).damage, 0);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 5);
}

#[test]
fn strangling_spores_reduces_both_stats_until_cleanup() {
    let mut game = scenario(P);
    let target = put(&mut game, Q, "Colossal Dreadmaw", Zone::Battlefield);
    put_cast(&mut game, "Strangling Spores", Some(Target::Card(target)));
    settle(&mut game);
    assert_eq!(stats(&game, target), (3, 3));
    game.finish_cleanup();
    assert_eq!(stats(&game, target), (6, 6));
}

#[test]
fn goblin_motivator_taps_to_give_an_opposing_creature_temporary_haste() {
    let mut game = scenario(P);
    let goblin = put_cast(&mut game, "Goblin Motivator", None);
    let target = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    settle(&mut game);
    reject(
        &mut game,
        Action::AnnounceActivate {
            card: goblin,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    game.state.objects[goblin as usize].summoning_sick = false;
    activate_zero(&mut game, goblin, Target::Card(target));
    assert!(game.object_view(goblin).tapped);
    assert!(game.keywords(target).contains(Keywords::HASTE));
    game.finish_cleanup();
    assert!(!game.keywords(target).contains(Keywords::HASTE));
}

#[test]
fn siegebreaker_giant_keeps_trample_and_removes_a_creatures_block_option() {
    let mut game = scenario(P);
    let giant = put_cast(&mut game, "Siegebreaker Giant", None);
    let blocker = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    settle(&mut game);
    assert!(game.keywords(giant).contains(Keywords::TRAMPLE));
    activate_zero(&mut game, giant, Target::Card(blocker));
    attack(&mut game, giant);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::Block {
            blocker,
            attacker: giant,
        },
    );
    act(&mut game, Action::FinishBlockers);
}

#[test]
fn banefire_changes_countering_and_prevention_at_five() {
    for value in [4, 5] {
        let mut game = scenario(P);
        let victim = put(&mut game, Q, "Colossal Dreadmaw", Zone::Battlefield);
        game.add_counter(victim, CounterKind::Shield, 1);
        let banefire = put(&mut game, P, "Banefire", Zone::Hand);
        let counter = put(&mut game, Q, "Counterspell", Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: banefire });
        act(&mut game, Action::ChooseX { value });
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(victim),
            },
        );
        pay(&mut game);
        let mut prevented = game.clone();
        settle(&mut prevented);
        assert_eq!(
            prevented.object_view(victim).damage,
            if value == 5 { 5 } else { 0 }
        );

        act(&mut game, Action::Pass);
        cast(&mut game, counter, Some(Target::Spell(banefire)));
        settle(&mut game);
        assert_eq!(
            game.object_view(victim).damage,
            if value == 5 { 5 } else { 0 }
        );
        assert_eq!(
            game.counter_count(victim, CounterKind::Shield),
            u64::from(value == 4)
        );
    }
}

#[test]
fn alpine_moon_names_a_nonbasic_and_changes_only_matching_opposing_lands() {
    let mut game = scenario(P);
    let own = put(&mut game, P, "Gateway Plaza", Zone::Battlefield);
    let opposing = put(&mut game, Q, "Gateway Plaza", Zone::Battlefield);
    let moon = put_cast(&mut game, "Alpine Moon", None);
    pass_pair(&mut game);
    let name = |name| Action::ChooseEntryValue {
        value: EntryChoiceValue::CardName(rustmage_core::CardName::from_name(name).unwrap()),
    };
    reject(&mut game, name("Swamp"));
    reject(&mut game, name("Shock"));
    act(&mut game, name("Gateway Plaza"));
    assert!(game.has_subtype(own, "Gate"));
    assert!(!game.has_subtype(opposing, "Gate"));
    act(&mut game, Action::Pass);
    let source = game.object_ref(moon);
    assert_eq!(
        game.legal_actions().iter().filter(|action| matches!(
            action, Action::TapGrantedMana { card, grantor, .. } if *card == opposing && *grantor == source
        )).count(),
        5,
    );
    game.move_object(moon, Zone::Graveyard);
    assert!(game.has_subtype(opposing, "Gate"));
}
