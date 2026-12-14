use super::{activate, pass_pair};
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const GO_SHINTAI: [&str; 5] = [
    "Go-Shintai of Ancient Wars",
    "Go-Shintai of Boundless Vigor",
    "Go-Shintai of Hidden Cruelty",
    "Go-Shintai of Lost Wisdom",
    "Go-Shintai of Shared Purpose",
];

fn enter_step(game: &mut Game, step: Step) {
    game.begin_step(step);
    game.prepare_triggers();
}

fn announce_activation(card: CardId) -> Action {
    Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    }
}

fn target(game: &mut Game, target: Target) {
    act(game, Action::ChooseTarget { target });
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

fn pay_object_cost(game: &mut Game, card: CardId) {
    let object = game.object_ref(card);
    act(game, Action::ChooseAdditionalCost { object });
}

#[test]
fn sanctum_of_all_can_decline_or_return_a_shrine_from_the_graveyard_without_shuffling() {
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player, "Sanctum of All", Zone::Battlefield);
    let shrine = put(&mut game, player, GO_SHINTAI[0], Zone::Graveyard);
    let other = put(&mut game, player, "Grizzly Bears", Zone::Graveyard);
    let untouched_library = game.state.players[player.index()].library.clone();
    enter_step(&mut game, Step::Upkeep);
    pass_pair(&mut game);
    let saved = game.snapshot();
    let mut declined = game.clone();
    act(&mut declined, Action::ChooseOptional { accept: false });
    settle(&mut declined);
    assert_eq!(declined.object_view(shrine).zone, Zone::Graveyard);
    assert_eq!(
        declined.state.players[player.index()].library,
        untouched_library
    );

    act(&mut game, Action::ChooseOptional { accept: true });
    act(
        &mut game,
        Action::ChooseSearchZones {
            library: false,
            graveyard: true,
        },
    );
    reject(&mut game, Action::ChooseSearch { card: other });
    reject(&mut game, Action::FinishSearch);
    act(&mut game, Action::ChooseSearch { card: shrine });
    act(&mut game, Action::FinishSearch);
    settle(&mut game);
    assert_eq!(game.object_view(shrine).zone, Zone::Battlefield);
    assert_eq!(
        game.state.players[player.index()].library,
        untouched_library
    );
    game.restore(&saved).unwrap();
    assert_eq!(game.object_view(shrine).zone, Zone::Graveyard);
}

#[test]
fn sanctum_of_all_doubles_other_shrines_at_six_and_stone_fangs_samples_each_resolution() {
    let player = Player::P0;
    for count in [5, 6] {
        let mut game = scenario(player);
        put(&mut game, player, "Sanctum of All", Zone::Battlefield);
        put(
            &mut game,
            player,
            "Sanctum of Stone Fangs",
            Zone::Battlefield,
        );
        let extras: Vec<_> = GO_SHINTAI[..count - 2]
            .iter()
            .map(|name| put(&mut game, player, name, Zone::Battlefield))
            .collect();
        put(&mut game, player.other(), GO_SHINTAI[4], Zone::Battlefield);
        enter_step(&mut game, Step::Main1);
        if count == 6 {
            choose(&mut game, |action| {
                matches!(action, Action::PutTrigger { .. })
            });
            assert_eq!(game.state.stack.len(), 2);
            game.move_object(extras[0], Zone::Exile);
        } else {
            assert_eq!(game.state.stack.len(), 1);
        }
        settle(&mut game);
        let life = if count == 6 { 10 } else { 5 };
        assert_eq!(game.state.players[player.index()].life, 20 + life);
        assert_eq!(game.state.players[player.other().index()].life, 20 - life);
    }
}

#[test]
fn sanctum_of_calm_waters_requires_the_discard_only_when_the_draw_is_accepted() {
    let player = Player::P0;
    for accept in [false, true] {
        let mut game = scenario(player);
        put(
            &mut game,
            player,
            "Sanctum of Calm Waters",
            Zone::Battlefield,
        );
        put(&mut game, player, GO_SHINTAI[0], Zone::Battlefield);
        let discard = put(&mut game, player, "Forest", Zone::Library);
        enter_step(&mut game, Step::Main1);
        pass_pair(&mut game);
        act(&mut game, Action::ChooseOptional { accept });
        if accept {
            assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 2);
            assert_eq!(game.object_view(discard).zone, Zone::Hand);
            act(&mut game, Action::Discard { card: discard });
            assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
        } else {
            assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);
            assert_eq!(game.object_view(discard).zone, Zone::Library);
        }
        settle(&mut game);
    }
}

#[test]
fn sanctum_of_fruitful_harvest_puts_the_live_shrine_count_into_one_chosen_color() {
    let player = Player::P0;
    let mut game = scenario(player);
    put(
        &mut game,
        player,
        "Sanctum of Fruitful Harvest",
        Zone::Battlefield,
    );
    put(&mut game, player, GO_SHINTAI[0], Zone::Battlefield);
    game.state.players[player.index()].mana = [0; 6];
    enter_step(&mut game, Step::Main1);
    assert_eq!(game.state.stack.len(), 1);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
    put(&mut game, player, GO_SHINTAI[1], Zone::Battlefield);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::ChooseMana {
            production: [1, 2, 0, 0, 0, 0],
        },
    );
    act(
        &mut game,
        Action::ChooseMana {
            production: [0, 3, 0, 0, 0, 0],
        },
    );
    assert_eq!(game.state.players[player.index()].mana, [0, 3, 0, 0, 0, 0]);
}

#[test]
fn shattered_heights_discards_an_exact_land_or_shrine_and_counts_only_controlled_shrines() {
    let player = Player::P0;
    for discard_name in ["Plains", GO_SHINTAI[0]] {
        let mut game = scenario(player);
        let shrine = put(
            &mut game,
            player,
            "Sanctum of Shattered Heights",
            Zone::Battlefield,
        );
        put(&mut game, player, GO_SHINTAI[1], Zone::Battlefield);
        put(&mut game, player.other(), GO_SHINTAI[2], Zone::Battlefield);
        let discard = put(&mut game, player, discard_name, Zone::Hand);
        let invalid = put(&mut game, player, "Opt", Zone::Hand);
        let creature = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
        act(&mut game, announce_activation(shrine));
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Player(player.other()),
            },
        );
        target(&mut game, Target::Card(creature));
        assert!(game.observe(player.other()).additional_cost.is_none());
        let object = game.object_ref(invalid);
        reject(&mut game, Action::ChooseAdditionalCost { object });
        pay_object_cost(&mut game, discard);
        pay(&mut game);
        assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
        settle(&mut game);
        assert_eq!(game.object_view(creature).damage, 2);
    }
}

#[test]
fn tranquil_light_reduces_only_generic_mana_even_with_six_controlled_shrines() {
    let player = Player::P0;
    let mut game = scenario(player);
    for name in GO_SHINTAI {
        put(&mut game, player, name, Zone::Battlefield);
    }
    let light = put(
        &mut game,
        player,
        "Sanctum of Tranquil Light",
        Zone::Battlefield,
    );
    let target = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 6];
    reject(&mut game, announce_activation(light));
    game.state.players[player.index()].mana = [1, 0, 0, 0, 0, 0];
    activate(&mut game, light, 0, Some(Target::Card(target)));
    settle(&mut game);
    assert!(game.object_view(target).tapped);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
}

#[test]
fn portcullis_vine_can_tap_and_sacrifice_itself_but_cannot_pay_with_a_nondefender() {
    let player = Player::P0;
    let mut game = scenario(player);
    let vine = put(&mut game, player, "Portcullis Vine", Zone::Battlefield);
    let unrelated = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    assert!(game.object_view(vine).keywords.contains(Keywords::DEFENDER));
    act(&mut game, announce_activation(vine));
    let object = game.object_ref(unrelated);
    reject(&mut game, Action::ChooseAdditionalCost { object });
    pay_object_cost(&mut game, vine);
    pay(&mut game);
    assert_eq!(game.object_view(vine).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
}

#[test]
fn run_afoul_makes_the_targeted_player_choose_one_flying_creature_without_targeting_it() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let grounded = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    let chosen = put(&mut game, opponent, "Serra Angel", Zone::Battlefield);
    let other = put(&mut game, opponent, "Serra Angel", Zone::Battlefield);
    game.state.objects[chosen as usize].gained_keywords = Keywords::HEXPROOF;
    let spell = put(&mut game, player, "Run Afoul", Zone::Hand);
    cast(&mut game, spell, Some(Target::Player(opponent)));
    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(opponent));
    let object = game.object_ref(grounded);
    reject(&mut game, Action::Sacrifice { object });
    let object = game.object_ref(chosen);
    act(&mut game, Action::Sacrifice { object });
    settle(&mut game);
    assert_eq!(game.object_view(chosen).zone, Zone::Graveyard);
    assert_eq!(game.object_view(other).zone, Zone::Battlefield);
}

#[test]
fn setessan_training_draws_and_stops_enchanting_a_creature_that_changes_controller() {
    let player = Player::P0;
    let mut game = scenario(player);
    let own = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    let aura = put(&mut game, player, "Setessan Training", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: aura });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    target(&mut game, Target::Card(own));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
    assert_eq!(stats(&game, own), (3, 2));
    assert!(game.object_view(own).keywords.contains(Keywords::TRAMPLE));
    game.change_controller(game.object_ref(own), player.other());
    act(&mut game, Action::Pass);
    assert_eq!(game.object_view(aura).zone, Zone::Graveyard);
    assert_eq!(stats(&game, own), (2, 2));
    assert!(!game.object_view(own).keywords.contains(Keywords::TRAMPLE));
}

#[test]
fn shacklegeist_taps_two_spirits_as_a_cost_and_cannot_block_grounded_attackers() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let spirit = put(&mut game, player, "Shacklegeist", Zone::Battlefield);
    let second = put(&mut game, player, "Roaming Ghostlight", Zone::Battlefield);
    let grounded = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    game.state.objects[spirit as usize].summoning_sick = true;
    assert!(game.object_view(spirit).keywords.contains(Keywords::FLYING));
    act(&mut game, announce_activation(spirit));
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(grounded),
        },
    );
    target(&mut game, Target::Card(enemy));
    let object = game.object_ref(grounded);
    reject(&mut game, Action::ChooseAdditionalCost { object });
    pay_object_cost(&mut game, spirit);
    pay_object_cost(&mut game, second);
    pay(&mut game);
    assert!(game.object_view(spirit).tapped);
    assert!(game.object_view(second).tapped);
    assert!(!game.object_view(enemy).tapped);
    settle(&mut game);
    assert!(game.object_view(enemy).tapped);

    let mut game = scenario(opponent);
    let defender = put(&mut game, player, "Shacklegeist", Zone::Battlefield);
    let grounded = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    let flyer = put(&mut game, opponent, "Serra Angel", Zone::Battlefield);
    enter_step(&mut game, Step::BeginCombat);
    pass_pair(&mut game);
    for card in [grounded, flyer] {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::Block {
            blocker: defender,
            attacker: grounded,
        },
    );
    act(
        &mut game,
        Action::Block {
            blocker: defender,
            attacker: flyer,
        },
    );
}

#[test]
fn siege_striker_can_tap_summoning_sick_contributors_and_hits_twice_with_its_boost() {
    let player = Player::P0;
    let mut game = scenario(player);
    let striker = put(&mut game, player, "Siege Striker", Zone::Battlefield);
    let first = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    game.state.objects[first as usize].summoning_sick = true;
    enter_step(&mut game, Step::BeginCombat);
    pass_pair(&mut game);
    act(&mut game, Action::Attack { card: striker });
    act(&mut game, Action::FinishAttackers);
    pass_pair(&mut game);
    for card in [first, second] {
        let object = game.object_ref(card);
        act(&mut game, Action::ChooseEffectObject { object });
    }
    act(&mut game, Action::FinishEffectChoice);
    assert_eq!(stats(&game, striker), (3, 3));
    assert!(
        game.object_view(striker)
            .keywords
            .contains(Keywords::DOUBLE_STRIKE)
    );
    pass_pair(&mut game);
    act(&mut game, Action::FinishBlockers);
    pass_pair(&mut game);
    assert_eq!(game.state.players[player.other().index()].life, 17);
    pass_pair(&mut game);
    assert_eq!(game.state.players[player.other().index()].life, 14);
}
