//! White spells, entry triggers, and activated abilities from the printed set.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn cast_card(game: &mut Game, player: Player, name: &str) -> CardId {
    let card = put(game, player, name, Zone::Hand);
    cast(game, card, None);
    card
}

fn activate(game: &mut Game, card: CardId) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
}

fn reach(game: &mut Game, stop: impl Fn(&Game) -> bool) {
    for _ in 0..24 {
        if stop(game) {
            return;
        }
        choose(game, |action| {
            matches!(action, Action::Pass | Action::PutTrigger { .. })
        });
    }
    panic!(
        "resolution did not reach expected choice: {:?}",
        game.state.pending
    );
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn combat_tricks_change_the_target_and_gain_life() {
    let player = Player::P0;
    for (name, boost, counters, keyword) in [
        ("Battlefield Promotion", 1, 1, Keywords::FIRST_STRIKE),
        ("Desperate Lunge", 2, 0, Keywords::FLYING),
    ] {
        let mut game = scenario(player);
        let creature = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        let spell = put(&mut game, player, name, Zone::Hand);
        cast(&mut game, spell, Some(Target::Card(creature)));
        settle(&mut game);
        assert_eq!(stats(&game, creature), (2 + boost, 2 + boost), "{name}");
        assert_eq!(game.state.players[player.index()].life, 22, "{name}");
        assert_eq!(
            game.counter_count(creature, CounterKind::PlusOne),
            counters,
            "{name}"
        );
        assert!(game.keywords(creature).contains(keyword), "{name}");
    }
}

#[test]
fn printed_creatures_resolve_and_white_entry_triggers_apply() {
    let player = Player::P1;
    let mut game = scenario(player);
    let own = put(&mut game, player, "Charmed Stray", Zone::Battlefield);
    let enemy = put(
        &mut game,
        player.other(),
        "Charmed Stray",
        Zone::Battlefield,
    );
    let other_name = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let entrant = cast_card(&mut game, player, "Charmed Stray");
    settle(&mut game);
    assert!(game.keywords(entrant).contains(Keywords::LIFELINK));
    assert_eq!(stats(&game, own), (2, 2));
    for card in [enemy, entrant, other_name] {
        assert_eq!(game.counter_count(card, CounterKind::PlusOne), 0);
    }

    for (name, printed, keywords) in [
        ("Bulwark Giant", (3, 6), Keywords::NONE),
        ("Enforcer Griffin", (3, 4), Keywords::FLYING),
        (
            "Sunblade Angel",
            (3, 3),
            Keywords::FLYING
                .union(Keywords::FIRST_STRIKE)
                .union(Keywords::VIGILANCE)
                .union(Keywords::LIFELINK),
        ),
    ] {
        game.state.players[player.index()].mana = [8; 6];
        let creature = cast_card(&mut game, player, name);
        settle(&mut game);
        assert_eq!(game.object_view(creature).zone, Zone::Battlefield, "{name}");
        assert_eq!(stats(&game, creature), printed, "{name}");
        assert_eq!(game.keywords(creature), keywords, "{name}");
    }
    assert_eq!(game.state.players[player.index()].life, 25);

    game.state.players[player.index()].mana = [8; 6];
    let sergeant = cast_card(&mut game, player, "Loxodon Sergeant");
    settle(&mut game);
    assert_eq!(stats(&game, sergeant), (3, 3));
    for card in [sergeant, own, entrant, other_name] {
        assert!(game.keywords(card).contains(Keywords::VIGILANCE));
    }
    assert!(!game.keywords(enemy).contains(Keywords::VIGILANCE));

    let lightshield = cast_card(&mut game, player, "Teyo's Lightshield");
    reach(&mut game, |game| {
        game.legal_actions().contains(&target(lightshield))
    });
    reject(&mut game, target(enemy));
    act(&mut game, target(lightshield));
    settle(&mut game);
    assert_eq!(stats(&game, lightshield), (1, 4));
    assert!(!game.keywords(lightshield).contains(Keywords::VIGILANCE));
}

#[test]
fn white_sweepers_use_controller_live_types_and_colors() {
    let player = Player::P1;
    let mut game = scenario(player);
    let own = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let flyer = put(&mut game, player, "Enforcer Griffin", Zone::Battlefield);
    let theirs = put(
        &mut game,
        player.other(),
        "Enforcer Griffin",
        Zone::Battlefield,
    );
    let their_land = put(&mut game, player.other(), "Island", Zone::Battlefield);
    cast_card(&mut game, player, "Bond of Discipline");
    settle(&mut game);
    assert!(game.object_view(theirs).tapped);
    assert!(!game.object_view(their_land).tapped);
    for card in [own, flyer] {
        assert!(!game.object_view(card).tapped);
        assert!(game.keywords(card).contains(Keywords::LIFELINK));
        game.state.objects[card as usize].tapped = true;
    }
    assert!(!game.keywords(theirs).contains(Keywords::LIFELINK));
    cast_card(&mut game, player, "Rally of Wings");
    settle(&mut game);
    assert!(!game.object_view(own).tapped);
    assert!(!game.object_view(flyer).tapped);
    assert!(game.object_view(theirs).tapped);
    assert_eq!(stats(&game, own), (2, 2));
    assert_eq!(stats(&game, flyer), (5, 6));
    assert_eq!(stats(&game, theirs), (3, 4));

    let friendly = put(
        &mut game,
        player,
        "Anim Pakal, Thousandth Moon",
        Zone::Battlefield,
    );
    let hostile = put(
        &mut game,
        player.other(),
        "Anim Pakal, Thousandth Moon",
        Zone::Battlefield,
    );
    cast_card(&mut game, player, "Ravnica at War");
    settle(&mut game);
    for card in [friendly, hostile] {
        assert_eq!(game.object_view(card).zone, Zone::Exile);
    }
    for card in [own, flyer, theirs, their_land] {
        assert_eq!(game.object_view(card).zone, Zone::Battlefield);
    }
}

#[test]
fn glory_creates_x_soldiers_and_at_ten_adds_the_same_number_of_angels() {
    let player = Player::P0;
    for x in [0, 9, 10] {
        let mut game = scenario(player);
        let spell = put(&mut game, player, "Finale of Glory", Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: spell });
        act(&mut game, Action::ChooseX { value: x });
        pay(&mut game);
        settle(&mut game);
        let tokens = game.observe(player).objects;
        let mut soldiers = 0;
        let mut angels = 0;
        for token in tokens
            .iter()
            .filter(|object| object.zone == Zone::Battlefield && object.is_token())
        {
            assert_eq!(token.controller, player);
            assert_eq!(token.colors, 1);
            assert!(game.keywords(token.id).contains(Keywords::VIGILANCE));
            match stats(&game, token.id) {
                (2, 2) => {
                    soldiers += 1;
                    assert!(game.has_subtype(token.id, "Soldier"));
                    assert!(!game.keywords(token.id).contains(Keywords::FLYING));
                }
                (4, 4) => {
                    angels += 1;
                    assert!(game.has_subtype(token.id, "Angel"));
                    assert!(game.keywords(token.id).contains(Keywords::FLYING));
                }
                actual => panic!("unexpected token {actual:?}"),
            }
        }
        assert_eq!(soldiers, x);
        assert_eq!(angels, if x == 10 { x } else { 0 });
    }
}

#[test]
fn white_proliferate_cards_use_their_printed_event_and_sequence() {
    let player = Player::P0;
    for event in ["apparition", "martyr", "strike"] {
        let mut game = scenario(player);
        let recipient = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        game.add_counter(recipient, CounterKind::PlusOne, 1);
        match event {
            "apparition" => {
                let attacker = put(&mut game, player, "Grateful Apparition", Zone::Battlefield);
                let walker = put(
                    &mut game,
                    player.other(),
                    "Ajani, Strength of the Pride",
                    Zone::Battlefield,
                );
                game.add_counter(walker, CounterKind::Loyalty, 5);
                assert!(game.keywords(attacker).contains(Keywords::FLYING));
                game.apply_damage_batch(&[DamageEvent {
                    source: game.damage_source(attacker),
                    target: Target::Card(walker),
                    amount: 1,
                    combat: true,
                    preventable: true,
                }]);
                assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 4);
            }
            "martyr" => {
                let martyr = put(&mut game, player, "Martyr for the Cause", Zone::Battlefield);
                let kill = put(&mut game, player, "Murder", Zone::Hand);
                cast(&mut game, kill, Some(Target::Card(martyr)));
            }
            "strike" => {
                let creature = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
                let spell = put(&mut game, player, "Wanderer's Strike", Zone::Hand);
                cast(&mut game, spell, Some(Target::Card(creature)));
                pass_pair(&mut game);
                assert_eq!(game.object_view(creature).zone, Zone::Exile);
            }
            _ => unreachable!(),
        }
        let choice = Action::ProliferatePermanent {
            object: game.object_ref(recipient),
        };
        reach(&mut game, |game| game.legal_actions().contains(&choice));
        act(&mut game, choice);
        act(&mut game, Action::FinishProliferate);
        settle(&mut game);
        assert_eq!(
            game.counter_count(recipient, CounterKind::PlusOne),
            2,
            "{event}"
        );
    }
}

#[test]
fn ignite_searches_for_two_planeswalkers_and_topple_only_destroys_artifacts() {
    let player = Player::P0;
    let mut game = scenario(player);
    let walker = put(
        &mut game,
        player,
        "Ajani, Strength of the Pride",
        Zone::Library,
    );
    let another = put(
        &mut game,
        player,
        "Chandra, Awakened Inferno",
        Zone::Library,
    );
    let creature = put(&mut game, player, "Bear Cub", Zone::Library);
    cast_card(&mut game, player, "Ignite the Beacon");
    pass_pair(&mut game);
    assert!(game.observe(player).search_choice.is_some());
    assert!(game.observe(player.other()).search_choice.is_none());
    reject(&mut game, Action::ChooseSearch { card: creature });
    for card in [walker, another] {
        act(&mut game, Action::ChooseSearch { card });
    }
    act(&mut game, Action::FinishSearch);
    assert_eq!(game.object_view(walker).zone, Zone::Hand);
    assert_eq!(game.object_view(another).zone, Zone::Hand);

    let artifact = put(&mut game, player.other(), "Goldhound", Zone::Battlefield);
    let creature = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let topple = put(&mut game, player, "Topple the Statue", Zone::Hand);
    for (recipient, zone) in [(artifact, Zone::Graveyard), (creature, Zone::Battlefield)] {
        let mut branch = game.clone();
        cast(&mut branch, topple, Some(Target::Card(recipient)));
        settle(&mut branch);
        assert_eq!(branch.object_view(recipient).zone, zone);
        if zone == Zone::Battlefield {
            assert!(branch.object_view(recipient).tapped);
        }
        assert_eq!(
            branch.state.players[player.index()].cards_drawn_this_turn,
            1
        );
    }
}

#[test]
fn white_activated_creatures_pay_tap_and_respect_recipients() {
    let player = Player::P1;
    let mut game = scenario(player);
    let enforcer = put(&mut game, player, "Law-Rune Enforcer", Zone::Battlefield);
    let screecher = put(&mut game, player, "War Screecher", Zone::Battlefield);
    let own = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let cheap = put(
        &mut game,
        player.other(),
        "Llanowar Elves",
        Zone::Battlefield,
    );
    let large = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    activate(&mut game, enforcer);
    reject(&mut game, target(cheap));
    act(&mut game, target(large));
    pay(&mut game);
    settle(&mut game);
    for card in [enforcer, large] {
        assert!(game.object_view(card).tapped);
    }
    assert!(!game.object_view(cheap).tapped);
    activate(&mut game, screecher);
    pay(&mut game);
    settle(&mut game);
    assert!(game.object_view(screecher).tapped);
    assert!(game.keywords(screecher).contains(Keywords::FLYING));
    assert_eq!(stats(&game, screecher), (1, 3));
    assert_eq!(stats(&game, own), (3, 3));
    assert_eq!(stats(&game, large), (3, 3));
}

#[test]
fn pouncing_lynx_has_first_strike_on_its_controllers_turn_only() {
    let player = Player::P0;
    let mut game = scenario(player);
    let ours = put(&mut game, player, "Pouncing Lynx", Zone::Battlefield);
    let theirs = put(
        &mut game,
        player.other(),
        "Pouncing Lynx",
        Zone::Battlefield,
    );
    let bear = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    assert!(game.keywords(ours).contains(Keywords::FIRST_STRIKE));
    assert!(!game.keywords(theirs).contains(Keywords::FIRST_STRIKE));
    assert!(!game.keywords(bear).contains(Keywords::FIRST_STRIKE));
    game.state.active = player.other();
    assert!(!game.keywords(ours).contains(Keywords::FIRST_STRIKE));
    assert!(game.keywords(theirs).contains(Keywords::FIRST_STRIKE));
}

#[test]
fn prison_realm_scry_survives_no_target_and_exiled_creature_returns() {
    let player = Player::P0;
    for with_target in [false, true] {
        let mut game = scenario(player);
        let friend = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let enemy =
            with_target.then(|| put(&mut game, player.other(), "Bear Cub", Zone::Battlefield));
        let realm = cast_card(&mut game, player, "Prison Realm");
        let old_top = game.top_library_card(player).unwrap();
        let scry = Action::ArrangeLibrary {
            card: old_top,
            destination: LibraryDestination::Bottom,
        };
        let mut resolved_scry = false;
        for _ in 0..24 {
            if game.state.pending == Pending::Priority && game.state.stack.is_empty() {
                break;
            }
            if game.legal_actions().contains(&scry) {
                assert!(game.observe(player.other()).library_choice.is_none());
                act(&mut game, scry.clone());
                resolved_scry = true;
            } else if let Some(enemy) = enemy
                && game.legal_actions().contains(&target(enemy))
            {
                reject(&mut game, target(friend));
                act(&mut game, target(enemy));
            } else {
                choose(&mut game, |action| {
                    matches!(action, Action::Pass | Action::PutTrigger { .. })
                });
            }
        }
        assert!(resolved_scry);
        assert_ne!(game.top_library_card(player), Some(old_top));
        if let Some(enemy) = enemy {
            assert_eq!(game.object_view(enemy).zone, Zone::Exile);
            game.move_object(realm, Zone::Graveyard);
            game.advance_entries();
            assert_eq!(game.object_view(enemy).zone, Zone::Battlefield);
            assert_eq!(game.object_view(enemy).controller, player.other());
        }
    }
}

#[test]
fn rising_populace_counts_other_friendly_creatures_and_planeswalkers_dying() {
    let player = Player::P0;
    let mut game = scenario(player);
    let populace = put(&mut game, player, "Rising Populace", Zone::Battlefield);
    let creature = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let walker = put(
        &mut game,
        player,
        "Ajani, Strength of the Pride",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 5);
    let hostile = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let exiled = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    for (id, zone, total) in [
        (creature, Zone::Graveyard, 1),
        (walker, Zone::Graveyard, 2),
        (hostile, Zone::Graveyard, 2),
        (exiled, Zone::Exile, 2),
    ] {
        game.move_object(id, zone);
        game.prepare_triggers();
        settle(&mut game);
        assert_eq!(game.counter_count(populace, CounterKind::PlusOne), total);
    }
}

#[test]
fn teyo_creates_a_defender_and_protects_only_its_controller() {
    let player = Player::P0;
    let mut game = scenario(player);
    let teyo = cast_card(&mut game, player, "Teyo, the Shieldmage");
    settle(&mut game);
    assert_eq!(game.counter_count(teyo, CounterKind::Loyalty), 5);
    let token = game.state.objects.len() as CardId;
    activate(&mut game, teyo);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(teyo, CounterKind::Loyalty), 3);
    assert_eq!(stats(&game, token), (0, 3));
    assert!(game.keywords(token).contains(Keywords::DEFENDER));
    assert!(game.has_subtype(token, "Wall"));

    let bolt = put(&mut game, player.other(), "Shock", Zone::Hand);
    act(&mut game, Action::Pass);
    act(&mut game, Action::AnnounceCast { card: bolt });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(player),
        },
    );
    act(&mut game, target(token));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 20);
    assert_eq!(game.object_view(token).zone, Zone::Battlefield);
}
