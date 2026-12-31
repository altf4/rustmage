use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

fn equip(game: &mut Game, equipment: CardId, ability: u16, bearer: CardId) {
    act(
        game,
        Action::AnnounceActivate {
            card: equipment,
            ability,
            counter_payment: Counters::default(),
        },
    );
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(bearer),
        },
    );
    pay(game);
    settle(game);
    assert_eq!(
        game.object_view(equipment).attached_to,
        Some(game.object_ref(bearer))
    );
}

#[test]
fn aligned_network_uses_live_power_for_all_creatures_and_returns_its_exact_exiles() {
    let player = Player::P0;
    let mut game = scenario(player);
    let network = put(&mut game, player, "Aligned Hedron Network", Zone::Hand);
    let large = put(&mut game, player, "Baneslayer Angel", Zone::Battlefield);
    let other_large = put(
        &mut game,
        player.other(),
        "Colossal Dreadmaw",
        Zone::Battlefield,
    );
    let small = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    let unrelated = put(&mut game, player.other(), "Baneslayer Angel", Zone::Exile);
    cast(&mut game, network, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let mut departed = game.clone();
    departed.move_object(network, Zone::Graveyard);
    settle(&mut departed);
    assert!(departed.on_battlefield(large));
    assert!(departed.on_battlefield(other_large));

    settle(&mut game);
    assert_eq!(game.object_view(large).zone, Zone::Exile);
    assert_eq!(game.object_view(other_large).zone, Zone::Exile);
    assert!(game.on_battlefield(small));
    game.move_object(network, Zone::Graveyard);
    settle(&mut game);
    assert!(game.on_battlefield(large));
    assert!(game.on_battlefield(other_large));
    assert_eq!(game.object_view(large).controller, player);
    assert_eq!(game.object_view(other_large).controller, player.other());
    assert_eq!(game.object_view(unrelated).zone, Zone::Exile);
}

#[test]
fn pathway_arrows_grants_the_bearer_an_ability_and_taps_only_a_colorless_creature_hit() {
    let player = Player::P1;
    let mut game = scenario(player);
    let arrows = put(&mut game, player, "Pathway Arrows", Zone::Battlefield);
    let bearer = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let colorless = put(&mut game, player.other(), "Ornithopter", Zone::Battlefield);
    let colored = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    equip(&mut game, arrows, 1, bearer);
    for (target, shielded, tapped, damage) in [
        (colorless, false, true, 1),
        (colored, false, false, 1),
        (colorless, true, false, 0),
    ] {
        let mut branch = game.clone();
        if shielded {
            branch.add_counter(target, CounterKind::Shield, 1);
        }
        let grantor = branch.object_ref(arrows);
        act(
            &mut branch,
            Action::AnnounceAttachedAbility {
                grantor,
                ability: 0,
            },
        );
        act(
            &mut branch,
            Action::ChooseTarget {
                target: Target::Card(target),
            },
        );
        pay(&mut branch);
        assert!(branch.object_view(bearer).tapped);
        assert!(!branch.object_view(arrows).tapped);
        branch.move_object(arrows, Zone::Graveyard);
        settle(&mut branch);
        let after = branch.object_view(target);
        assert_eq!((after.tapped, after.damage), (tapped, damage));
    }
}

#[test]
fn slab_hammer_returns_a_controlled_land_and_modifies_the_original_wearer() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let hammer = put(&mut game, player, "Slab Hammer", Zone::Battlefield);
    let bearer = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let borrowed_land = put(&mut game, opponent, "Forest", Zone::Battlefield);
    game.record_control(game.object_ref(borrowed_land), player, None);
    let opponent_land = put(&mut game, opponent, "Forest", Zone::Battlefield);
    equip(&mut game, hammer, 0, bearer);
    assert_eq!(stats(&game, bearer), (2, 2));
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: bearer });
    act(&mut game, Action::FinishAttackers);
    game.move_object(hammer, Zone::Graveyard);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);

    let mut decline = game.clone();
    act(&mut decline, Action::DeclineResolutionMana);
    assert!(decline.on_battlefield(borrowed_land));
    assert_eq!(stats(&decline, bearer), (2, 2));

    let cost = |game: &Game, card| Action::ChooseAdditionalCost {
        object: game.object_ref(card),
    };
    let illegal = cost(&game, opponent_land);
    reject(&mut game, illegal);
    let legal = cost(&game, borrowed_land);
    act(&mut game, legal);
    act(&mut game, Action::PayResolutionMana { payment: [0; 6] });
    let returned = game.object_view(borrowed_land);
    assert_eq!((returned.zone, returned.owner), (Zone::Hand, opponent));
    assert_eq!(stats(&game, bearer), (4, 4));
}

#[test]
fn hedron_blade_adds_stats_and_triggers_once_for_multiple_colorless_blockers() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let blade = put(&mut game, player, "Hedron Blade", Zone::Battlefield);
    let bearer = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let first = put(&mut game, opponent, "Ornithopter", Zone::Battlefield);
    let second = put(&mut game, opponent, "Circuit Mender", Zone::Battlefield);
    let colored = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    equip(&mut game, blade, 0, bearer);
    assert_eq!(stats(&game, bearer), (3, 3));
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: bearer });
    act(&mut game, Action::FinishAttackers);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let block = |blocker| Action::Block {
        blocker,
        attacker: bearer,
    };

    let mut colored_branch = game.clone();
    act(&mut colored_branch, block(colored));
    act(&mut colored_branch, Action::FinishBlockers);
    assert!(colored_branch.state.stack.is_empty());
    assert!(
        !colored_branch
            .keywords(bearer)
            .contains(Keywords::DEATHTOUCH)
    );

    act(&mut game, block(first));
    act(&mut game, block(second));
    act(&mut game, Action::FinishBlockers);
    assert_eq!(game.state.stack.len(), 1);
    game.move_object(blade, Zone::Exile);
    settle(&mut game);
    assert_eq!(stats(&game, bearer), (2, 2));
    assert!(game.keywords(bearer).contains(Keywords::DEATHTOUCH));
}

#[test]
fn hedron_archive_taps_for_two_colorless_or_pays_two_and_sacrifices_to_draw_two() {
    let player = Player::P0;
    let mut game = scenario(player);
    let archive = put(&mut game, player, "Hedron Archive", Zone::Battlefield);
    let draw = Action::AnnounceActivate {
        card: archive,
        ability: 1,
        counter_payment: Counters::default(),
    };
    let two = [0, 0, 0, 0, 0, 2];
    let mut mana = game.clone();
    mana.state.players[player.index()].mana = [0; 6];
    act(
        &mut mana,
        Action::ActivateMana {
            card: archive,
            ability: 0,
            production: two,
            payment: [0; 6],
            counter_payment: Counters::default(),
        },
    );
    assert!(mana.on_battlefield(archive) && mana.object_view(archive).tapped);
    assert_eq!(mana.state.players[player.index()].mana, two);
    reject(&mut mana, draw.clone());

    let first = put(&mut game, player, "Plains", Zone::Library);
    let second = put(&mut game, player, "Island", Zone::Library);
    game.state.players[player.index()].mana = two;
    act(&mut game, draw);
    act(&mut game, Action::PayCosts { payment: two });
    assert_eq!(game.object_view(archive).zone, Zone::Graveyard);
    assert_eq!(game.object_view(second).zone, Zone::Library);
    settle(&mut game);
    for id in [first, second] {
        assert_eq!(game.object_view(id).zone, Zone::Hand);
    }
}
