use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn target(game: &mut Game, card: CardId) {
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(card),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

fn announce(game: &mut Game, card: CardId, ability: u16) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
}

fn printed_route(game: &mut Game, player: Player) {
    let cost = game
        .observe(player)
        .cost_choices
        .iter()
        .find(|option| option.activation_route == Some(ActivationCostRoute::Printed))
        .unwrap()
        .index;
    act(game, Action::ChooseActivationCost { cost });
}

#[test]
fn blade_copies_after_attachment_and_loses_copy_when_detached() {
    let player = Player::P0;
    let mut game = scenario(player);
    let model = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let blade = put(&mut game, player, "Blade of Shared Souls", Zone::Hand);
    cast(&mut game, blade, None);
    passes(&mut game);
    passes(&mut game);
    let rebel = game.object_view(blade).attached_to.unwrap().card;
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(rebel),
        },
    );
    target(&mut game, model);
    passes(&mut game);
    act(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(game.object_view(rebel).name, "Hill Giant");
    assert_eq!(stats(&game, rebel), (3, 3));
    game.unattach(game.object_ref(blade));
    assert_eq!(stats(&game, rebel), (2, 2));
}

#[test]
fn blue_twilight_steals_below_five_and_copies_at_five() {
    let player = Player::P0;
    let mut game = scenario(player);
    let victim = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    let costly = put(
        &mut game,
        player.other(),
        "Ghalta, Primal Hunger",
        Zone::Battlefield,
    );
    let spell = put(&mut game, player, "Blue Sun's Twilight", Zone::Hand);
    game.add_counter(victim, CounterKind::PlusOne, 1);

    let mut unaffordable = game.clone();
    unaffordable.state.players[player.index()].mana = [0, 5, 0, 0, 0, 0];
    reject(&mut unaffordable, Action::AnnounceCast { card: spell });

    for x in [4, 5] {
        let mut branch = game.clone();
        act(&mut branch, Action::AnnounceCast { card: spell });
        assert_eq!(branch.x_choice().unwrap().intervals[0].minimum, 4);
        reject(&mut branch, Action::ChooseX { value: 3 });
        act(&mut branch, Action::ChooseX { value: x });
        reject(
            &mut branch,
            Action::ChooseTarget {
                target: Target::Card(costly),
            },
        );
        target(&mut branch, victim);
        pay(&mut branch);

        if x == 5 {
            let mut returned = branch.clone();
            returned.move_object(victim, Zone::Exile);
            returned.move_object(victim, Zone::Battlefield);
            settle(&mut returned);
            assert_eq!(returned.object_view(victim).controller, player.other());
            assert!(
                !returned
                    .observe(player)
                    .objects
                    .iter()
                    .any(|object| { object.zone == Zone::Battlefield && object.is_token() })
            );
        }

        settle(&mut branch);
        assert_eq!(branch.object_view(victim).controller, player);
        assert_eq!(stats(&branch, victim), (4, 4));
        let copies = branch
            .observe(player)
            .objects
            .into_iter()
            .filter(|object| {
                object.zone == Zone::Battlefield && object.is_token() && object.name == "Hill Giant"
            })
            .collect::<Vec<_>>();
        assert_eq!(copies.len(), usize::from(x == 5));
        if let Some(copy) = copies.first() {
            assert_eq!(stats(&branch, copy.id), (3, 3));
        }
    }
}

#[test]
fn native_mycosynth_projects_types_by_zone_without_revealing_private_cards() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let provider = put(&mut game, player, "Encroaching Mycosynth", Zone::Hand);
    let hidden = put(&mut game, player, "Grizzly Bears", Zone::Hand);
    let enemy = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    let friendly = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    cast(&mut game, provider, None);
    settle(&mut game);
    assert_eq!(game.object_view(hidden).kinds & 16, 16);
    assert_eq!(game.object_view(friendly).kinds & 16, 16);
    assert_eq!(game.object_view(enemy).kinds & 16, 0);
    assert!(
        !game
            .observe(opponent)
            .objects
            .iter()
            .any(|object| object.id == hidden)
    );
    game.move_object(provider, Zone::Exile);
    assert_eq!(game.object_view(hidden).kinds & 16, 0);
    assert_eq!(game.object_view(friendly).kinds & 16, 0);
}

#[test]
fn gauntlet_grants_loyalty_to_the_planeswalker_and_copies_an_existing_counter() {
    let player = Player::P0;
    let mut game = scenario(player);
    let gauntlet = put(&mut game, player, "Ichormoon Gauntlet", Zone::Battlefield);
    let walker = put(
        &mut game,
        player,
        "Ajani, Caller of the Pride",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 13);
    let target_permanent = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    game.add_counter(target_permanent, CounterKind::Oil, 1);
    game.add_counter(target_permanent, CounterKind::PlusOne, 1);
    let spell = put(&mut game, player, "Divination", Zone::Hand);
    cast(&mut game, spell, None);
    target(&mut game, target_permanent);
    passes(&mut game);
    act(
        &mut game,
        Action::ChooseTargetExistingCounterKindToPut {
            counter: CounterKind::Oil,
        },
    );
    settle(&mut game);
    assert_eq!(game.counter_count(target_permanent, CounterKind::Oil), 2);
    assert_eq!(
        game.counter_count(target_permanent, CounterKind::PlusOne),
        1
    );

    let source = game.object_ref(walker);
    let grantor = game.object_ref(gauntlet);
    let mut extra = game.clone();
    act(
        &mut extra,
        Action::AnnouncePlaneswalkerGrant {
            source,
            grantor,
            ability: 1,
        },
    );
    pay(&mut extra);
    settle(&mut extra);
    assert_eq!(extra.counter_count(walker, CounterKind::Loyalty), 1);
    assert_eq!(
        extra.observe(player).turn_schedule.unwrap().pending,
        vec![ExtraTurnView {
            player,
            count: 1,
            power_up_prohibited: false,
            damage_prevention_prohibited: false,
            end_trigger: None,
        }]
    );

    let grant = Action::AnnouncePlaneswalkerGrant {
        source,
        grantor,
        ability: 0,
    };
    act(&mut game, grant.clone());
    pay(&mut game);
    passes(&mut game);
    act(&mut game, Action::ProliferatePermanent { object: source });
    act(&mut game, Action::FinishProliferate);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 14);
    reject(&mut game, grant);
    reject(
        &mut game,
        Action::AnnouncePlaneswalkerGrant {
            source,
            grantor,
            ability: 1,
        },
    );
}

#[test]
fn tekuthal_repeats_proliferate_and_pays_mixed_qualifying_counters() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let dominus = put(
        &mut game,
        player,
        "Tekuthal, Inquiry Dominus",
        Zone::Battlefield,
    );
    let bear = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let artifact = put(&mut game, player, "Swiftfoot Boots", Zone::Battlefield);
    let walker = put(
        &mut game,
        player,
        "Ajani, Caller of the Pride",
        Zone::Battlefield,
    );
    game.add_counter(bear, CounterKind::PlusOne, 1);
    game.add_counter(artifact, CounterKind::Oil, 1);
    game.add_counter(walker, CounterKind::Loyalty, 4);
    announce(&mut game, dominus, 0);
    printed_route(&mut game, player);
    for (card, counter) in [
        (bear, CounterKind::PlusOne),
        (artifact, CounterKind::Oil),
        (walker, CounterKind::Loyalty),
    ] {
        let object = game.object_ref(card);
        act(
            &mut game,
            Action::ChooseCreatureCounterCost { object, counter },
        );
    }
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(dominus, CounterKind::Indestructible), 1);

    game.state.players[opponent.index()].poison_counters = 1;
    game.state.players[player.index()].mana = [8; 6];
    let spell = put(&mut game, player, "Vivisurgeon's Insight", Zone::Hand);
    cast(&mut game, spell, None);
    passes(&mut game);
    for _ in 0..2 {
        act(&mut game, Action::ProliferatePlayer { player: opponent });
        act(&mut game, Action::FinishProliferate);
    }
    assert_eq!(game.state.players[opponent.index()].poison_counters, 3);
}

#[test]
fn unctus_combines_animated_base_and_live_bonus_and_grants_a_tap_trigger() {
    let player = Player::P0;
    let mut game = scenario(player);
    let unctus = put(
        &mut game,
        player,
        "Unctus, Grand Metatect",
        Zone::Battlefield,
    );
    let artifact = put(&mut game, player, "Swiftfoot Boots", Zone::Battlefield);
    let bear = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let retrofit = put(&mut game, player, "Unctus's Retrofitter", Zone::Hand);
    cast(&mut game, retrofit, None);
    passes(&mut game);
    target(&mut game, artifact);
    settle(&mut game);
    assert_eq!(game.object_view(retrofit).toxic, 1);
    assert_eq!(stats(&game, artifact), (5, 5));
    game.move_object(retrofit, Zone::Exile);
    assert!(!game.object_view(artifact).is_creature());

    announce(&mut game, unctus, 0);
    if matches!(game.state.pending, Pending::Targets { .. }) {
        target(&mut game, bear);
        printed_route(&mut game, player);
    } else {
        printed_route(&mut game, player);
        target(&mut game, bear);
    }
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(bear).colors & 2, 2);
    assert_eq!(game.object_view(bear).kinds & 16, 16);
    assert_eq!(stats(&game, bear), (3, 3));
    game.tap_objects(&[bear]);
    game.prepare_triggers();
    passes(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
    choose(&mut game, |action| matches!(action, Action::Discard { .. }));
}
