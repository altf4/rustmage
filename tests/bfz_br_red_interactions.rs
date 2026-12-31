//! BFZ red cards whose outcomes depend on distinct targets, payment or timing.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn aim(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

#[test]
fn serpentine_spike_keeps_its_distinct_damage_slots_and_exiles_only_actual_victims() {
    let p = Player::P0;
    let q = p.other();
    let mut root = scenario(p);
    let spell = put(&mut root, p, "Serpentine Spike", Zone::Hand);
    let three = put(&mut root, q, "Colossal Dreadmaw", Zone::Battlefield);
    let four = put(&mut root, q, "Hill Giant", Zone::Battlefield);
    let announce = Action::AnnounceCast { card: spell };
    reject(&mut root, announce.clone());

    let two = put(&mut root, q, "Grizzly Bears", Zone::Battlefield);
    root.add_counter(two, CounterKind::Shield, 1);
    let bounce = put(&mut root, p, "Unsummon", Zone::Hand);
    let destroy = put(&mut root, p, "Murder", Zone::Hand);
    act(&mut root, announce);
    act(&mut root, aim(two));
    reject(&mut root, aim(two));
    act(&mut root, aim(three));
    reject(&mut root, aim(three));
    act(&mut root, aim(four));
    if root.legal_actions().contains(&Action::FinishTargets) {
        act(&mut root, Action::FinishTargets);
    }
    pay(&mut root);
    assert_eq!(root.object_view(spell).colors, 0);

    for bounce_middle in [false, true] {
        let mut game = root.clone();
        if bounce_middle {
            cast(&mut game, bounce, Some(Target::Card(three)));
        }
        settle(&mut game);
        assert_eq!(game.object_view(four).zone, Zone::Exile);
        assert_eq!(game.counter_count(two, CounterKind::Shield), 0);
        assert_eq!(game.object_view(two).damage, 0);
        cast(&mut game, destroy, Some(Target::Card(two)));
        settle(&mut game);
        assert_eq!(game.object_view(two).zone, Zone::Graveyard);
        if bounce_middle {
            assert_eq!(game.object_view(three).zone, Zone::Hand);
        } else {
            assert_eq!(game.object_view(three).damage, 3);
            let kill = put(&mut game, p, "Murder", Zone::Hand);
            let mut after_cleanup = game.clone();
            cast(&mut game, kill, Some(Target::Card(three)));
            settle(&mut game);
            assert_eq!(game.object_view(three).zone, Zone::Exile);
            after_cleanup.finish_cleanup();
            assert_eq!(after_cleanup.state.active, q);
            after_cleanup.state.players[q.index()].mana = [0, 0, 2, 0, 0, 1];
            let kill_next_turn = put(&mut after_cleanup, q, "Murder", Zone::Hand);
            cast(
                &mut after_cleanup,
                kill_next_turn,
                Some(Target::Card(three)),
            );
            settle(&mut after_cleanup);
            assert_eq!(after_cleanup.object_view(three).zone, Zone::Graveyard);
        }
    }
}

#[test]
fn barrage_tyrant_sacrifices_another_live_colorless_creature_and_uses_its_power() {
    let p = Player::P1;
    let q = p.other();
    let mut game = scenario(p);
    let tyrant = put(&mut game, p, "Barrage Tyrant", Zone::Battlefield);
    let artifact = put(&mut game, p, "Manalith", Zone::Battlefield);
    let colored = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let enemy = put(&mut game, q, "Ornithopter", Zone::Battlefield);
    let announce = Action::AnnounceActivate {
        card: tyrant,
        ability: 0,
        counter_payment: Counters::default(),
    };
    reject(&mut game, announce.clone());

    let donor = put(&mut game, p, "Vestige of Emrakul", Zone::Battlefield);
    let recolor = put(&mut game, p, "Cerulean Wisps", Zone::Hand);
    let mut recolored = game.clone();
    cast(&mut recolored, recolor, Some(Target::Card(donor)));
    settle(&mut recolored);
    assert_eq!(recolored.object_view(donor).colors, colors::BLUE);
    reject(&mut recolored, announce.clone());

    let grow = put(&mut game, p, "Giant Growth", Zone::Hand);
    cast(&mut game, grow, Some(Target::Card(donor)));
    settle(&mut game);
    assert_eq!(stats(&game, donor), (6, 7));
    game.state.players[p.index()].mana = [0, 0, 0, 1, 0, 2];
    act(&mut game, announce);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(q),
        },
    );
    for card in [tyrant, artifact, colored, enemy] {
        let object = game.object_ref(card);
        reject(&mut game, Action::ChooseAdditionalCost { object });
    }
    let object = game.object_ref(donor);
    act(&mut game, Action::ChooseAdditionalCost { object });
    pay(&mut game);
    assert_eq!(game.object_view(donor).zone, Zone::Graveyard);
    assert_eq!(game.state.players[p.index()].mana, [0; 6]);
    settle(&mut game);
    assert_eq!(game.state.players[q.index()].life, 14);
    assert_eq!(game.state.players[q.index()].damage_received_this_turn, 6);
}

#[test]
fn stonewaker_creates_an_elemental_that_exiles_at_the_next_players_end_step() {
    let p = Player::P1;
    let q = p.other();
    let mut root = scenario(q);
    let source = put(&mut root, p, "Akoum Stonewaker", Zone::Battlefield);
    let land = put(&mut root, p, "Mountain", Zone::Library);
    let spiral = put(&mut root, p, "Growth Spiral", Zone::Hand);
    act(&mut root, Action::Pass);
    cast(&mut root, spiral, None);
    passes(&mut root);
    let object = root.object_ref(land);
    act(&mut root, Action::PutHandLand { object });
    root.state.players[p.index()].mana = [0, 0, 0, 1, 0, 2];
    passes(&mut root);

    let mut declined = root.clone();
    act(&mut declined, Action::DeclineResolutionMana);
    settle(&mut declined);
    assert_eq!(declined.controlled_token_ids(p).count(), 0);

    act(
        &mut root,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 1, 0, 2],
        },
    );
    settle(&mut root);
    let elementals: Vec<_> = root.controlled_token_ids(p).collect();
    assert_eq!(elementals.len(), 1);
    let token = elementals[0];
    assert_eq!(stats(&root, token), (3, 1));
    assert_eq!(root.object_view(token).colors, colors::RED);
    assert!(root.has_subtype(token, "Elemental"));
    assert!(
        root.keywords(token)
            .contains(Keywords::TRAMPLE.union(Keywords::HASTE))
    );

    root.move_object(source, Zone::Graveyard);
    root.change_controller(root.object_ref(token), q);
    assert_eq!(root.state.active, q);
    assert!(root.on_battlefield(token));
    root.begin_step(Step::End);
    root.prepare_triggers();
    settle(&mut root);
    assert!(!root.on_battlefield(token));
}

#[test]
fn zada_copies_a_spell_its_controller_cast_for_each_other_creature_in_the_chosen_order() {
    let p = Player::P0;
    let q = p.other();
    let mut root = scenario(p);
    let zada = put(&mut root, p, "Zada, Hedron Grinder", Zone::Battlefield);
    let cub = put(&mut root, p, "Bear Cub", Zone::Battlefield);
    let giant = put(&mut root, p, "Hill Giant", Zone::Battlefield);
    let enemy = put(&mut root, q, "Grizzly Bears", Zone::Battlefield);

    let mut opposing_cast = root.clone();
    let growth = put(&mut opposing_cast, q, "Giant Growth", Zone::Hand);
    act(&mut opposing_cast, Action::Pass);
    cast(&mut opposing_cast, growth, Some(Target::Card(zada)));
    settle(&mut opposing_cast);
    assert_eq!(stats(&opposing_cast, zada), (6, 6));
    assert_eq!(stats(&opposing_cast, cub), (2, 2));
    assert_eq!(stats(&opposing_cast, enemy), (2, 2));

    let growth = put(&mut root, p, "Giant Growth", Zone::Hand);
    cast(&mut root, growth, Some(Target::Card(zada)));
    passes(&mut root);
    for card in [enemy, zada] {
        let object = root.object_ref(card);
        reject(&mut root, Action::ChooseEffectObject { object });
    }
    let first = root.object_ref(cub);
    let second = root.object_ref(giant);
    act(&mut root, Action::ChooseEffectObject { object: first });
    reject(&mut root, Action::ChooseEffectObject { object: first });
    act(&mut root, Action::ChooseEffectObject { object: second });
    passes(&mut root);
    assert_eq!(stats(&root, giant), (6, 6));
    assert_eq!(stats(&root, cub), (2, 2));
    assert_eq!(stats(&root, zada), (3, 3));
    settle(&mut root);
    assert_eq!(stats(&root, cub), (5, 5));
    assert_eq!(stats(&root, zada), (6, 6));
    assert_eq!(stats(&root, enemy), (2, 2));
}

#[test]
fn dragonmaster_outcast_checks_six_lands_twice_before_creating_a_flying_five_five() {
    let p = Player::P1;
    let q = p.other();
    let mut root = scenario(p);
    let outcast = put(&mut root, p, "Dragonmaster Outcast", Zone::Hand);
    cast(&mut root, outcast, None);
    settle(&mut root);
    assert_eq!(stats(&root, outcast), (1, 1));
    for _ in 0..5 {
        put(&mut root, p, "Mountain", Zone::Battlefield);
        put(&mut root, q, "Island", Zone::Battlefield);
    }
    let upkeep = |game: &mut Game| {
        game.begin_step(Step::Upkeep);
        game.prepare_triggers();
    };

    let mut five = root.clone();
    upkeep(&mut five);
    assert!(five.state.stack.is_empty());
    assert_eq!(five.controlled_token_ids(p).count(), 0);

    let sixth = put(&mut root, p, "Mountain", Zone::Battlefield);
    upkeep(&mut root);
    assert_eq!(root.state.stack.len(), 1);
    let mut interrupted = root.clone();
    act(&mut interrupted, Action::Pass);
    let gift = put(&mut interrupted, q, "Generous Gift", Zone::Hand);
    cast(&mut interrupted, gift, Some(Target::Card(sixth)));
    settle(&mut interrupted);
    assert_eq!(interrupted.object_view(sixth).zone, Zone::Graveyard);
    assert!(
        interrupted
            .controlled_token_ids(p)
            .all(|id| !interrupted.has_subtype(id, "Dragon"))
    );

    settle(&mut root);
    let dragons: Vec<_> = root.controlled_token_ids(p).collect();
    assert_eq!(dragons.len(), 1);
    let dragon = dragons[0];
    assert!(root.has_subtype(dragon, "Dragon"));
    assert_eq!(stats(&root, dragon), (5, 5));
    assert_eq!(root.object_view(dragon).colors, colors::RED);
    assert!(root.keywords(dragon).contains(Keywords::FLYING));
}
