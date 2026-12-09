//! Rules scenarios for ONE's black cards at collector numbers 79–91.

use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn ambulatory_edifice_pays_before_the_reflexive_target_is_chosen() {
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let bear = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        let edifice = put(&mut game, player, "Ambulatory Edifice", Zone::Hand);
        cast(&mut game, edifice, None);
        pass_pair(&mut game);
        assert!(game.state.stack.last().unwrap().targets.is_empty());
        pass_pair(&mut game);
        let mut declined = game.clone();
        act(&mut declined, Action::ChooseOptional { accept: false });
        assert_eq!(declined.state.players[player.index()].life, 20);
        assert!(declined.state.stack.is_empty());

        act(&mut game, Action::ChooseOptional { accept: true });
        assert_eq!(game.state.players[player.index()].life, 18);
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(bear),
            },
        );
        settle(&mut game);
        assert_eq!((game.stats(bear).power, game.stats(bear).toughness), (1, 1));
    }
}

#[test]
fn anoint_uses_the_target_controllers_live_counter_threshold() {
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut scenario = scenario(player);
        let large = put(&mut scenario, player, "Hill Giant", Zone::Battlefield);
        let small = put(&mut scenario, opponent, "Bear Cub", Zone::Battlefield);
        let anoint = put(&mut scenario, player, "Anoint with Affliction", Zone::Hand);
        for (target, steal, exiled) in [
            (large, false, false),
            (large, true, true),
            (small, false, true),
        ] {
            let mut game = scenario.clone();
            game.state.players[opponent.index()].poison_counters = 2;
            cast(&mut game, anoint, Some(Target::Card(target)));
            if steal {
                game.state.players[opponent.index()].poison_counters = 3;
                game.record_control(game.object_ref(target), opponent, None);
            }
            settle(&mut game);
            assert_eq!(
                game.object_view(target).zone,
                if exiled {
                    Zone::Exile
                } else {
                    Zone::Battlefield
                }
            );
        }
    }
}

#[test]
fn toxic_combat_turns_on_corrupted_then_drown_proliferates() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let insect = put(&mut game, player, "Bilious Skulldweller", Zone::Battlefield);
    let skirge = put(&mut game, player, "Bonepicker Skirge", Zone::Battlefield);
    let target = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let drown = put(&mut game, player, "Drown in Ichor", Zone::Hand);
    assert!(game.keywords(insect).contains(Keywords::DEATHTOUCH));
    assert!(game.keywords(skirge).contains(Keywords::FLYING));
    assert!(!game.keywords(skirge).contains(Keywords::LIFELINK));
    game.state.players[opponent.index()].poison_counters = 2;
    let source = game.damage_source(insect);
    game.apply_damage_batch(&[DamageEvent {
        source,
        target: Target::Player(opponent),
        amount: 1,
        combat: true,
        preventable: true,
    }]);
    assert!(!game.advance_replacements(false));
    assert_eq!(game.state.players[opponent.index()].poison_counters, 3);
    assert_eq!(game.state.players[opponent.index()].life, 19);
    assert!(
        game.keywords(skirge)
            .contains(Keywords::DEATHTOUCH.union(Keywords::LIFELINK))
    );

    cast(&mut game, drown, Some(Target::Card(target)));
    pass_pair(&mut game);
    assert_eq!(
        (game.stats(target).power, game.stats(target).toughness),
        (-1, -1)
    );
    act(&mut game, Action::ProliferatePlayer { player: opponent });
    act(&mut game, Action::FinishProliferate);
    assert_eq!(game.state.players[opponent.index()].poison_counters, 4);
    assert_eq!(game.object_view(target).zone, Zone::Graveyard);
}

#[test]
fn drivnod_doubles_the_actual_blightbelly_death() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    put(
        &mut game,
        player,
        "Drivnod, Carnage Dominus",
        Zone::Battlefield,
    );
    let rat = put(&mut game, player, "Blightbelly Rat", Zone::Battlefield);
    game.state.players[opponent.index()].poison_counters = 1;
    assert_eq!(game.object_view(rat).toxic, 1);
    game.move_object(rat, Zone::Graveyard);
    game.prepare_triggers();
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut game, |action| {
            matches!(action, Action::PutTrigger { .. })
        });
    }
    assert_eq!(game.state.stack.len(), 2);
    for _ in 0..2 {
        pass_pair(&mut game);
        act(&mut game, Action::ProliferatePlayer { player: opponent });
        act(&mut game, Action::FinishProliferate);
    }
    assert_eq!(game.state.players[opponent.index()].poison_counters, 3);
}

#[test]
fn drivnod_exiles_three_owned_creature_cards_and_pays_a_phyrexian_alternative() {
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let drivnod = put(
            &mut game,
            player,
            "Drivnod, Carnage Dominus",
            Zone::Battlefield,
        );
        let rat = put(&mut game, player, "Blightbelly Rat", Zone::Graveyard);
        let skirge = put(&mut game, player, "Bonepicker Skirge", Zone::Graveyard);
        let land = put(&mut game, player, "Swamp", Zone::Graveyard);
        let foreign = put(&mut game, player.other(), "Hill Giant", Zone::Graveyard);
        let payment = [0, 0, 1, 0, 0, 0];
        game.state.players[player.index()].mana = payment;
        let activation = Action::AnnounceActivate {
            card: drivnod,
            ability: 0,
            counter_payment: Counters::default(),
        };
        reject(&mut game, activation.clone());

        let insect = put(&mut game, player, "Bilious Skulldweller", Zone::Graveyard);
        act(&mut game, activation);
        let cost = game
            .observe(player)
            .cost_choices
            .into_iter()
            .find(|choice| choice.activation_route == Some(ActivationCostRoute::PhyrexianLife))
            .unwrap()
            .index;
        act(&mut game, Action::ChooseActivationCost { cost });
        for card in [land, foreign] {
            let object = game.object_ref(card);
            reject(&mut game, Action::ChooseAdditionalCost { object });
        }
        for card in [rat, skirge, insect] {
            let object = game.object_ref(card);
            act(&mut game, Action::ChooseAdditionalCost { object });
            assert_eq!(game.object_view(card).zone, Zone::Graveyard);
        }
        act(&mut game, Action::PayCosts { payment });
        assert_eq!(game.state.players[player.index()].life, 18);
        assert_eq!(game.state.players[player.index()].mana, [0; 6]);
        for card in [rat, skirge, insect] {
            assert_eq!(game.object_view(card).zone, Zone::Exile);
        }
        assert_eq!(game.object_view(land).zone, Zone::Graveyard);
        assert_eq!(game.object_view(foreign).zone, Zone::Graveyard);
        assert_eq!(game.counter_count(drivnod, CounterKind::Indestructible), 0);
        settle(&mut game);
        assert_eq!(game.counter_count(drivnod, CounterKind::Indestructible), 1);
    }
}

#[test]
fn black_sun_twilight_can_return_at_five_without_a_target() {
    let player = Player::P1;
    let mut game = scenario(player);
    let twilight = put(&mut game, player, "Black Sun's Twilight", Zone::Hand);
    let own = put(&mut game, player, "Hill Giant", Zone::Graveyard);
    let foreign = put(&mut game, player.other(), "Hill Giant", Zone::Graveyard);
    for x in [4, 5] {
        let mut branch = game.clone();
        act(&mut branch, Action::AnnounceCast { card: twilight });
        act(&mut branch, Action::ChooseX { value: x });
        if branch.legal_actions().contains(&Action::FinishTargets) {
            act(&mut branch, Action::FinishTargets);
        }
        pay(&mut branch);
        pass_pair(&mut branch);
        if x == 5 {
            let object = branch.object_ref(foreign);
            reject(&mut branch, Action::SelectGraveyardReturn { object });
            let object = branch.object_ref(own);
            act(&mut branch, Action::SelectGraveyardReturn { object });
            assert_eq!(branch.object_view(own).zone, Zone::Battlefield);
            assert!(branch.object_view(own).tapped);
        } else {
            assert_eq!(branch.object_view(own).zone, Zone::Graveyard);
        }
    }
}

#[test]
fn annihilating_glare_accepts_either_additional_cost() {
    use rustmage::AdditionalCostRoute;

    let player = Player::P0;
    let opponent = player.other();
    let mut initial = scenario(player);
    let glare = put(&mut initial, player, "Annihilating Glare", Zone::Hand);
    let artifact = put(&mut initial, player, "Short Bow", Zone::Battlefield);
    let land = put(&mut initial, player, "Forest", Zone::Battlefield);
    let creature = put(&mut initial, opponent, "Hill Giant", Zone::Battlefield);
    initial.state.players[player.index()].mana = [0, 0, 1, 0, 0, 4];
    act(&mut initial, Action::AnnounceCast { card: glare });
    for route in [AdditionalCostRoute::Nonmana, AdditionalCostRoute::Mana] {
        let mut game = initial.clone();
        let choice = game
            .observe(player)
            .cost_choices
            .into_iter()
            .find(|choice| choice.additional_cost_route == Some(route))
            .unwrap();
        act(&mut game, Action::ChooseSpellCost { cost: choice.index });
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(creature),
            },
        );
        if route == AdditionalCostRoute::Nonmana {
            let wrong = game.object_ref(land);
            reject(&mut game, Action::ChooseAdditionalCost { object: wrong });
            let object = game.object_ref(artifact);
            act(&mut game, Action::ChooseAdditionalCost { object });
        }
        let generic = if route == AdditionalCostRoute::Mana {
            4
        } else {
            0
        };
        act(
            &mut game,
            Action::PayCosts {
                payment: [0, 0, 1, 0, 0, generic],
            },
        );
        settle(&mut game);
        assert_eq!(game.object_view(creature).zone, Zone::Graveyard);
        assert_eq!(
            game.object_view(artifact).zone,
            if generic == 0 {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
    }
}

#[test]
fn archfiend_checks_its_counter_after_removal_or_at_departure() {
    let player = Player::P0;
    let mut game = scenario(player);
    let archfiend = put(&mut game, player, "Archfiend of the Dross", Zone::Hand);
    cast(&mut game, archfiend, None);
    settle(&mut game);
    assert_eq!(game.counter_count(archfiend, CounterKind::Oil), 4);
    let casualty = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    game.move_object(casualty, Zone::Graveyard);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.state.players[player.other().index()].life, 18);

    game.set_counters(archfiend, Counters::of(CounterKind::Oil, 1));
    game.begin_step(Step::Upkeep);
    game.prepare_triggers();
    let mut departed = game.clone();
    departed.move_object(archfiend, Zone::Exile);
    settle(&mut departed);
    assert!(departed.outcome().is_none());
    settle(&mut game);
    assert_eq!(game.outcome(), Some(Outcome::Winner(player.other())));
}
