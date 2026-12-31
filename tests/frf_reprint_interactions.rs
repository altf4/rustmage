//! Fate Reforged reprints through their existing, shared card definitions.
use crate::support::*;
use rustmage_core::{
    cards::{CounterKind, Keywords, colors},
    engine::*,
};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn arashin_cleric_and_douse_in_gloom_gain_life_only_as_their_effects_resolve() {
    let mut game = scenario(P);
    let cleric = put(&mut game, P, "Arashin Cleric", Zone::Hand);
    cast(&mut game, cleric, None);
    passes(&mut game);
    assert_eq!(stats(&game, cleric), (1, 3));
    assert_eq!(game.state.players[0].life, 20);
    settle(&mut game);
    assert_eq!(game.state.players[0].life, 23);

    let host = put(&mut game, Q, "Sibsig Host", Zone::Battlefield);
    for (name, damage, life) in [("Douse in Gloom", 2, 25), ("Bathe in Dragonfire", 4, 23)] {
        let mut branch = game.clone();
        let card = put(&mut branch, P, name, Zone::Hand);
        act(&mut branch, Action::AnnounceCast { card });
        reject(
            &mut branch,
            Action::ChooseTarget {
                target: Target::Player(Q),
            },
        );
        act(
            &mut branch,
            Action::ChooseTarget {
                target: Target::Card(host),
            },
        );
        if branch.legal_actions().contains(&Action::FinishTargets) {
            act(&mut branch, Action::FinishTargets);
        }
        pay(&mut branch);
        let mut escaped = branch.clone();
        escaped.move_object(host, Zone::Hand);
        settle(&mut escaped);
        assert_eq!(escaped.state.players[0].life, 23, "{name}");

        settle(&mut branch);
        assert_eq!(branch.object_view(host).damage, damage, "{name}");
        assert_eq!(branch.state.players[0].life, life, "{name}");
        assert_eq!(branch.state.players[1].life, 20);
    }
}

#[test]
fn enhanced_awareness_triggers_prowess_before_drawing_three_and_discarding_one() {
    for (name, power, toughness) in [
        ("Lotus-Eye Mystics", 3, 2),
        ("Jeskai Sage", 1, 1),
        ("Lotus Path Djinn", 2, 3),
    ] {
        let mut game = scenario(P);
        let monk = put(&mut game, P, name, Zone::Battlefield);
        let spell = put(&mut game, P, "Enhanced Awareness", Zone::Hand);
        let drawn = put(&mut game, P, "Island", Zone::Library);
        assert_eq!(
            game.keywords(monk).contains(Keywords::FLYING),
            name == "Lotus Path Djinn"
        );
        cast(&mut game, spell, None);
        passes(&mut game);
        assert_eq!(stats(&game, monk), (power + 1, toughness + 1), "{name}");
        assert_eq!(game.state.players[0].cards_drawn_this_turn, 0);
        passes(&mut game);
        assert_eq!(game.state.players[0].cards_drawn_this_turn, 3);
        assert_eq!(game.object_view(drawn).zone, Zone::Hand);
        assert!(game.observe(Q).objects.iter().all(|row| row.id != drawn));
        reject(&mut game, Action::Pass);
        act(&mut game, Action::Discard { card: drawn });
        settle(&mut game);
        assert_eq!(game.object_view(drawn).zone, Zone::Graveyard);
        assert_eq!(
            game.observe(P)
                .objects
                .iter()
                .filter(|row| row.zone == Zone::Hand)
                .count(),
            2
        );
        game.finish_cleanup();
        assert_eq!(stats(&game, monk), (power, toughness), "{name}");
    }
}

#[test]
fn ethereal_ambush_with_one_card_hides_the_surveyors_color_and_flying_until_turn_up() {
    let mut game = scenario(P);
    for &id in &game.state.players[0].library.clone() {
        game.move_object(id, Zone::Exile);
    }
    let surveyor = put(&mut game, P, "Aven Surveyor", Zone::Library);
    let ambush = put(&mut game, P, "Ethereal Ambush", Zone::Hand);
    cast(&mut game, ambush, None);
    settle(&mut game);
    assert!(game.state.players[0].library.is_empty());
    assert_eq!(game.observe(P).face_down_permanents.len(), 1);
    let artifact = put(&mut game, Q, "Mind Stone", Zone::Battlefield);
    let enchantment = put(&mut game, Q, "Phyrexian Arena", Zone::Battlefield);
    let colored = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let reach = put(&mut game, P, "Reach of Shadows", Zone::Hand);
    let earth = put(&mut game, P, "Return to the Earth", Zone::Hand);
    for card in [earth, reach] {
        let mut branch = game.clone();
        act(&mut branch, Action::AnnounceCast { card });
        reject(
            &mut branch,
            Action::ChooseTarget {
                target: Target::Card(surveyor),
            },
        );
    }
    choose(
        &mut game,
        |a| matches!(a, Action::BeginFaceUp { object,.. } if object.card == surveyor),
    );
    choose(&mut game, |a| matches!(a, Action::PayFaceUp { .. }));
    assert!(game.keywords(surveyor).contains(Keywords::FLYING));
    assert!(game.state.stack.is_empty());
    for (spell, target) in [
        (earth, artifact),
        (earth, enchantment),
        (earth, surveyor),
        (reach, surveyor),
    ] {
        let mut branch = game.clone();
        cast(&mut branch, spell, Some(Target::Card(target)));
        settle(&mut branch);
        assert_eq!(branch.object_view(target).zone, Zone::Graveyard);
    }
    act(&mut game, Action::AnnounceCast { card: earth });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(colored),
        },
    );
}

#[test]
fn cunning_strike_still_hits_ugin_and_draws_when_only_its_creature_target_leaves() {
    let mut game = scenario(P);
    let victim = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let ugin = put(&mut game, Q, "Ugin, the Spirit Dragon", Zone::Battlefield);
    game.add_counter(ugin, CounterKind::Loyalty, 7);
    let spell = put(&mut game, P, "Cunning Strike", Zone::Hand);
    announce(
        &mut game,
        spell,
        &[Target::Card(victim), Target::Card(ugin)],
    );
    game.move_object(victim, Zone::Exile);
    let mut neither = game.clone();
    neither.move_object(ugin, Zone::Hand);
    settle(&mut neither);
    assert_eq!(neither.state.players[0].cards_drawn_this_turn, 0);
    settle(&mut game);
    assert_eq!(game.counter_count(ugin, CounterKind::Loyalty), 5);
    assert_eq!(game.state.players[0].cards_drawn_this_turn, 1);
}

#[test]
fn harsh_sustenance_counts_creatures_even_when_damage_to_a_player_is_prevented() {
    let mut game = scenario(P);
    let efreet = put(&mut game, P, "Smoldering Efreet", Zone::Battlefield);
    put(&mut game, P, "Typhoid Rats", Zone::Battlefield);
    put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let spell = put(&mut game, P, "Harsh Sustenance", Zone::Hand);
    let shield = put(&mut game, P, "Bandage", Zone::Hand);
    for (shielded, target, ours, theirs) in [
        (Q, Target::Player(Q), 22, 19),
        // Two damage kills the Efreet. Its controller prevents one of its two points.
        (P, Target::Card(efreet), 21, 20),
    ] {
        let mut branch = game.clone();
        cast(&mut branch, shield, Some(Target::Player(shielded)));
        settle(&mut branch);
        cast(&mut branch, spell, Some(target));
        settle(&mut branch);
        assert_eq!(branch.state.players[0].life, ours);
        assert_eq!(branch.state.players[1].life, theirs);
        assert_eq!(branch.on_battlefield(efreet), shielded == Q);
    }
}

#[test]
fn will_of_the_naga_and_tasigurs_cruelty_can_pay_all_generic_costs_with_delve() {
    for (name, fuel_count, mana, target_count) in [
        ("Will of the Naga", 4, [0, 2, 0, 0, 0, 0], 0),
        ("Will of the Naga", 4, [0, 2, 0, 0, 0, 0], 1),
        ("Tasigur's Cruelty", 5, [0, 0, 1, 0, 0, 0], 0),
    ] {
        let mut game = scenario(P);
        let fuel: Vec<_> = (0..fuel_count)
            .map(|_| put(&mut game, P, "Island", Zone::Graveyard))
            .collect();
        let card = put(&mut game, P, name, Zone::Hand);
        let victim = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
        let hand = ["Swamp", "Forest", "Island"].map(|land| put(&mut game, Q, land, Zone::Hand));
        game.state.players[0].mana = mana;
        act(&mut game, Action::AnnounceCast { card });
        if target_count == 1 {
            act(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Card(victim),
                },
            );
        }
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        }
        act(&mut game, Action::BeginDelve);
        act(&mut game, Action::ChooseCastCost { clause: 0 });
        for &id in &fuel {
            let object = game.object_ref(id);
            act(&mut game, Action::ChooseDelver { object });
        }
        pay(&mut game);
        assert!(
            fuel.iter()
                .all(|&id| game.object_view(id).zone == Zone::Exile),
            "{name}"
        );
        assert_eq!(game.state.players[0].mana, [0; 6]);
        if name == "Tasigur's Cruelty" {
            passes(&mut game);
            for &card in &hand[..2] {
                assert_eq!(game.actor(), Some(Q));
                act(&mut game, Action::Discard { card });
            }
            assert_eq!(game.object_view(hand[2]).zone, Zone::Hand);
            assert!(
                hand[..2]
                    .iter()
                    .all(|&id| game.object_view(id).zone == Zone::Graveyard)
            );
        }
        settle(&mut game);
        assert_eq!(game.object_view(victim).tapped, target_count == 1);
    }
}

#[test]
fn flamewake_phoenix_rechecks_ferocious_before_offering_the_red_payment_and_must_attack() {
    let mut game = scenario(P);
    let phoenix = put(&mut game, P, "Flamewake Phoenix", Zone::Graveyard);
    put(&mut game, P, "Great-Horn Krushok", Zone::Battlefield);
    put(&mut game, Q, "Feral Krushok", Zone::Battlefield);
    let mut below = game.clone();
    below.begin_step(Step::BeginCombat);
    below.prepare_triggers();
    assert!(below.state.stack.is_empty());

    let boar = put(&mut game, P, "Gore Swine", Zone::Battlefield);
    let mut opposing = game.clone();
    opposing.state.active = Q;
    opposing.begin_step(Step::BeginCombat);
    opposing.prepare_triggers();
    assert!(opposing.state.stack.is_empty());

    game.begin_step(Step::BeginCombat);
    game.prepare_triggers();
    assert_eq!(game.state.stack.len(), 1);
    let mut lost = game.clone();
    lost.move_object(boar, Zone::Hand);
    settle(&mut lost);
    assert_eq!(lost.object_view(phoenix).zone, Zone::Graveyard);

    passes(&mut game);
    let mut decline = game.clone();
    act(&mut decline, Action::DeclineResolutionMana);
    assert_eq!(decline.object_view(phoenix).zone, Zone::Graveyard);
    reject(
        &mut game,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 0, 1],
        },
    );
    act(
        &mut game,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 1, 0, 0],
        },
    );
    settle(&mut game);
    assert_eq!(game.object_view(phoenix).zone, Zone::Battlefield);
    assert_eq!(stats(&game, phoenix), (2, 2));
    assert!(
        game.keywords(phoenix)
            .contains(Keywords::FLYING.union(Keywords::HASTE))
    );
    passes(&mut game);
    reject(&mut game, Action::FinishAttackers);
    act(&mut game, Action::Attack { card: phoenix });
    act(&mut game, Action::FinishAttackers);
}

#[test]
fn stolen_lightning_shrieker_stops_enabling_wandering_champion_but_its_owner_shuffles() {
    let mut game = scenario(P);
    let champion = put(&mut game, P, "Wandering Champion", Zone::Battlefield);
    let red = put(&mut game, P, "Lightning Shrieker", Zone::Hand);
    let spare = put(&mut game, P, "Island", Zone::Hand);
    put(&mut game, Q, "Lotus Path Djinn", Zone::Battlefield);
    cast(&mut game, red, None);
    settle(&mut game);
    assert!(
        game.keywords(red).contains(
            Keywords::FLYING
                .union(Keywords::TRAMPLE)
                .union(Keywords::HASTE)
        )
    );
    game.begin_step(Step::BeginCombat);
    game.prepare_triggers();
    passes(&mut game);
    act(&mut game, Action::Attack { card: champion });
    act(&mut game, Action::FinishAttackers);
    passes(&mut game);
    act(&mut game, Action::FinishBlockers);
    passes(&mut game);
    assert_eq!(game.state.players[1].life, 17);
    assert_eq!(game.state.stack.len(), 1);
    let mut kept = game.clone();
    passes(&mut kept);
    assert!(
        kept.legal_actions()
            .contains(&Action::Discard { card: spare })
    );

    game.change_controller(game.object_ref(red), Q);
    settle(&mut game);
    assert_eq!(game.object_view(spare).zone, Zone::Hand);
    assert_eq!(game.state.players[0].cards_drawn_this_turn, 0);
    // Finish combat, pass the second main phase, then resolve the end-step trigger.
    passes(&mut game);
    passes(&mut game);
    passes(&mut game);
    assert_eq!(game.state.step, Step::End);
    settle(&mut game);
    assert!(game.state.players[0].library.contains(&red));
    assert!(!game.state.players[1].library.contains(&red));
}

#[test]
fn ambush_krotiq_can_return_the_outcast_and_leave_its_flying_spirit_to_block() {
    let mut game = scenario(P);
    let outcast = put(&mut game, P, "Sandsteppe Outcast", Zone::Hand);
    cast(&mut game, outcast, None);
    passes(&mut game);
    act(&mut game, Action::ChooseMode { mode: 1 });
    settle(&mut game);
    let spirit = game
        .observe(P)
        .objects
        .into_iter()
        .find(|row| row.is_token() && row.has_subtype("Spirit"))
        .unwrap();
    assert_eq!(stats(&game, spirit.id), (1, 1));
    assert_eq!(spirit.colors, colors::WHITE);
    assert!(spirit.keywords.contains(Keywords::FLYING));
    let krotiq = put(&mut game, P, "Ambush Krotiq", Zone::Hand);
    cast(&mut game, krotiq, None);
    passes(&mut game);
    passes(&mut game);
    let object = game.object_ref(outcast);
    act(&mut game, Action::ChooseEffectObject { object });
    settle(&mut game);
    assert_eq!(game.object_view(outcast).zone, Zone::Hand);
    assert!(game.keywords(krotiq).contains(Keywords::TRAMPLE));

    let attacker = put(&mut game, Q, "Aven Skirmisher", Zone::Battlefield);
    game.state.active = Q;
    game.state.priority = Q;
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: attacker });
    act(&mut game, Action::FinishAttackers);
    passes(&mut game);
    reject(
        &mut game,
        Action::Block {
            attacker,
            blocker: krotiq,
        },
    );
    act(
        &mut game,
        Action::Block {
            attacker,
            blocker: spirit.id,
        },
    );
    act(&mut game, Action::FinishBlockers);
    let blast = put(&mut game, Q, "Sandblast", Zone::Hand);
    game.state.players[1].mana = [1, 0, 0, 0, 0, 2];
    cast(&mut game, blast, Some(Target::Card(spirit.id)));
    settle(&mut game);
    assert!(!game.on_battlefield(spirit.id));
}
