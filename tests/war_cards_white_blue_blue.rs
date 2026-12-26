//! Blue card scenarios for amass, combat, card selection and stack interaction.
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

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn army(game: &Game, player: Player, power: i128) -> CardId {
    let armies: Vec<_> = game
        .observe(player)
        .objects
        .into_iter()
        .filter(|object| {
            object.zone == Zone::Battlefield
                && object.controller == player
                && object.has_subtype("Army")
        })
        .collect();
    let [army] = armies.as_slice() else {
        panic!("expected one Army, saw {armies:?}");
    };
    assert!(army.is_token() && army.has_subtype("Zombie"));
    assert_eq!(army.card, Card::from_catalogue_id(11159));
    assert_eq!(army.colors, 4);
    assert_eq!(stats(game, army.id), (power, power));
    army.id
}

#[test]
fn augur_sees_three_reveals_only_a_spell_and_allows_private_bottom_order() {
    let player = Player::P1;
    let mut game = scenario(player);
    let outside = put(&mut game, player, "Opt", Zone::Library);
    let land = put(&mut game, player, "Island", Zone::Library);
    let spell = put(&mut game, player, "Shock", Zone::Library);
    let creature = put(&mut game, player, "Bear Cub", Zone::Library);
    let augur = cast_card(&mut game, player, "Augur of Bolas");
    pass_pair(&mut game);
    pass_pair(&mut game);
    assert_eq!(stats(&game, augur), (1, 3));
    let view = game.observe(player).library_selection.unwrap();
    assert_eq!(
        view.remaining
            .iter()
            .map(|card| card.id)
            .collect::<Vec<_>>(),
        [creature, spell, land]
    );
    assert!(game.observe(player.other()).library_selection.is_none());
    for card in [outside, land, creature] {
        reject(&mut game, Action::SelectLibrary { card });
    }
    act(&mut game, Action::SelectLibrary { card: spell });
    if game
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(&mut game, Action::FinishLibrarySelection);
    }
    for card in [creature, land] {
        act(&mut game, Action::OrderLibraryBottom { card });
    }
    settle(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Hand);
    assert!(
        game.observe(player.other())
            .known_hand
            .contains(&game.object_ref(spell))
    );
    assert_eq!(game.top_library_card(player), Some(outside));
    assert_eq!(
        &game.state.players[player.index()].library[..2],
        &[land, creature]
    );
}

#[test]
fn bond_mills_before_selecting_two_own_spells_and_exiles_itself() {
    let player = Player::P0;
    let mut game = scenario(player);
    let own_size = game.state.players[player.index()].library.len();
    let foreign_size = game.state.players[player.other().index()].library.len();
    let sorcery = put(&mut game, player, "Divination", Zone::Library);
    let creature = put(&mut game, player, "Bear Cub", Zone::Library);
    let instant = put(&mut game, player, "Shock", Zone::Library);
    let foreign = put(&mut game, player.other(), "Opt", Zone::Library);
    let bond = cast_card(&mut game, player, "Bond of Insight");
    pass_pair(&mut game);
    assert_eq!(
        game.state.players[player.index()].library.len(),
        own_size - 1
    );
    assert_eq!(
        game.state.players[player.other().index()].library.len(),
        foreign_size - 3
    );
    for card in [foreign, creature] {
        let creature = game.object_ref(card);
        reject(
            &mut game,
            Action::SelectGraveyardReturn { object: creature },
        );
    }
    for card in [instant, sorcery] {
        let object = game.object_ref(card);
        act(&mut game, Action::SelectGraveyardReturn { object });
    }
    if game
        .legal_actions()
        .contains(&Action::FinishGraveyardReturn)
    {
        act(&mut game, Action::FinishGraveyardReturn);
    }
    assert_eq!(game.object_view(instant).zone, Zone::Hand);
    assert_eq!(game.object_view(sorcery).zone, Zone::Hand);
    assert_eq!(game.object_view(bond).zone, Zone::Exile);
}

#[test]
fn amass_cards_create_reuse_and_replace_the_exact_army() {
    let player = Player::P0;
    let mut game = scenario(player);
    let physical_zombie = put(&mut game, player, "Naga Eternal", Zone::Battlefield);
    let enemy_zombie = put(&mut game, player.other(), "Naga Eternal", Zone::Battlefield);
    let aven = cast_card(&mut game, player, "Aven Eternal");
    settle(&mut game);
    assert!(game.keywords(aven).contains(Keywords::FLYING));
    let first = army(&game, player, 1);
    let skylord = cast_card(&mut game, player, "Eternal Skylord");
    settle(&mut game);
    assert_eq!(army(&game, player, 3), first);
    assert!(game.keywords(first).contains(Keywords::FLYING));
    for card in [skylord, physical_zombie, enemy_zombie] {
        assert!(!game.keywords(card).contains(Keywords::FLYING));
    }
    cast_card(&mut game, player, "Relentless Advance");
    settle(&mut game);
    assert_eq!(army(&game, player, 6), first);
    let dismissal = put(&mut game, player, "Callous Dismissal", Zone::Hand);
    cast(&mut game, dismissal, Some(Target::Card(first)));
    settle(&mut game);
    let fresh = army(&game, player, 1);
    assert_ne!(first, fresh);
    assert!(!game.on_battlefield(first));
    assert!(game.keywords(fresh).contains(Keywords::FLYING));
}

#[test]
fn commence_is_uncounterable_and_amasses_from_the_post_draw_hand() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    put(&mut game, player, "Forest", Zone::Hand);
    put(&mut game, player, "Island", Zone::Hand);
    let epic = cast_card(&mut game, player, "Commence the Endgame");
    act(&mut game, Action::Pass);
    let negate = put(&mut game, opponent, "Negate", Zone::Hand);
    cast(&mut game, negate, Some(Target::Spell(epic)));
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 2);
    assert_eq!(game.hand_count(player), 4);
    army(&game, player, 4);
}

#[test]
fn lazotep_protects_the_new_army_and_other_permanents_before_priority() {
    let player = Player::P0;
    let mut game = scenario(player);
    let land = put(&mut game, player, "Island", Zone::Battlefield);
    let foreign = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    cast_card(&mut game, player, "Lazotep Plating");
    settle(&mut game);
    let army = army(&game, player, 1);
    for card in [army, land] {
        assert!(game.keywords(card).contains(Keywords::HEXPROOF));
    }
    assert!(!game.keywords(foreign).contains(Keywords::HEXPROOF));

    act(&mut game, Action::Pass);
    let shock = put(&mut game, player.other(), "Shock", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: shock });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(player),
        },
    );
    reject(&mut game, target(army));
    act(&mut game, target(foreign));
    pay(&mut game);
    settle(&mut game);
}

#[test]
fn counterspells_handle_payment_exile_scry_and_amass() {
    let player = Player::P0;
    let mut initial = scenario(player.other());
    let creature = cast_card(&mut initial, player.other(), "Bear Cub");
    act(&mut initial, Action::Pass);
    for paid in [true, false] {
        let mut game = initial.clone();
        let crush = put(&mut game, player, "Crush Dissent", Zone::Hand);
        cast(&mut game, crush, Some(Target::Spell(creature)));
        pass_pair(&mut game);
        if paid {
            choose(&mut game, |action| {
                matches!(action, Action::PayResolutionMana { .. })
            });
        } else {
            act(&mut game, Action::DeclineResolutionMana);
        }
        settle(&mut game);
        assert_eq!(
            game.object_view(creature).zone,
            if paid {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            }
        );
        army(&game, player, 2);
    }

    let mut game = initial;
    let escape = put(&mut game, player, "No Escape", Zone::Hand);
    let top = game.top_library_card(player).unwrap();
    cast(&mut game, escape, Some(Target::Spell(creature)));
    pass_pair(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Exile);
    act(
        &mut game,
        Action::ArrangeLibrary {
            card: top,
            destination: LibraryDestination::Bottom,
        },
    );
    settle(&mut game);
    assert_ne!(game.top_library_card(player), Some(top));
}

#[test]
fn blue_proliferate_cards_expose_the_correct_event_and_draw_order() {
    let player = Player::P1;
    for name in [
        "Contentious Plan",
        "Kiora's Dambreaker",
        "Flux Channeler",
        "Guildpact Informant",
    ] {
        let mut game = scenario(player);
        let recipient = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        game.add_counter(recipient, CounterKind::PlusOne, 1);
        match name {
            "Contentious Plan" => {
                cast_card(&mut game, player, name);
                pass_pair(&mut game);
            }
            "Kiora's Dambreaker" => {
                let source = cast_card(&mut game, player, name);
                pass_pair(&mut game);
                pass_pair(&mut game);
                assert_eq!(stats(&game, source), (5, 6));
            }
            "Flux Channeler" => {
                put(&mut game, player, name, Zone::Battlefield);
                cast_card(&mut game, player, "Bear Cub");
                settle(&mut game);
                assert_eq!(game.counter_count(recipient, CounterKind::PlusOne), 1);
                cast_card(&mut game, player, "Divination");
                pass_pair(&mut game);
            }
            "Guildpact Informant" => {
                let source = put(&mut game, player, name, Zone::Battlefield);
                assert!(game.keywords(source).contains(Keywords::FLYING));
                game.apply_damage_batch(&[DamageEvent {
                    source: game.damage_source(source),
                    target: Target::Player(player.other()),
                    amount: 1,
                    combat: true,
                    preventable: true,
                }]);
                game.prepare_triggers();
                pass_pair(&mut game);
            }
            _ => unreachable!(),
        }
        assert_eq!(
            game.state.players[player.index()].cards_drawn_this_turn,
            0,
            "{name}"
        );
        let object = game.object_ref(recipient);
        act(&mut game, Action::ProliferatePermanent { object });
        act(&mut game, Action::FinishProliferate);
        settle(&mut game);
        assert_eq!(
            game.counter_count(recipient, CounterKind::PlusOne),
            2,
            "{name}"
        );
        let draws = match name {
            "Contentious Plan" => 1,
            "Flux Channeler" => 2,
            _ => 0,
        };
        assert_eq!(
            game.state.players[player.index()].cards_drawn_this_turn,
            draws,
            "{name}"
        );
    }
}

#[test]
fn blue_activated_creatures_exercise_evasion_loot_and_graveyard_recovery() {
    let player = Player::P0;
    let mut game = scenario(player);
    let skulker = put(&mut game, player, "Ashiok's Skulker", Zone::Battlefield);
    let visionary = put(&mut game, player, "Erratic Visionary", Zone::Battlefield);
    let weird = put(&mut game, player, "Spellkeeper Weird", Zone::Battlefield);
    activate(&mut game, skulker);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, skulker), (3, 5));
    assert!(game.keywords(skulker).contains(Keywords::CANT_BE_BLOCKED));

    let top = put(&mut game, player, "Opt", Zone::Library);
    activate(&mut game, visionary);
    pay(&mut game);
    pass_pair(&mut game);
    assert!(game.object_view(visionary).tapped);
    assert_eq!(game.object_view(top).zone, Zone::Hand);
    act(&mut game, Action::Discard { card: top });
    settle(&mut game);
    assert_eq!(game.object_view(top).zone, Zone::Graveyard);

    let enemy = put(&mut game, player.other(), "Opt", Zone::Graveyard);
    let land = put(&mut game, player, "Island", Zone::Graveyard);
    activate(&mut game, weird);
    reject(&mut game, target(enemy));
    reject(&mut game, target(land));
    act(&mut game, target(top));
    pay(&mut game);
    assert_eq!(game.object_view(weird).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.object_view(top).zone, Zone::Hand);
}

#[test]
fn transmutation_removes_abilities_and_resets_base_stats() {
    let player = Player::P0;
    let mut game = scenario(player);
    let flyer = put(
        &mut game,
        player.other(),
        "Air Elemental",
        Zone::Battlefield,
    );
    game.add_counter(flyer, CounterKind::PlusOne, 1);
    let aura = put(&mut game, player, "Kasmina's Transmutation", Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(flyer)));
    settle(&mut game);
    assert_eq!(stats(&game, flyer), (2, 2));
    assert!(game.has_subtype(flyer, "Elemental"));
    assert_eq!(game.object_view(flyer).colors, 2);
    assert!(!game.keywords(flyer).contains(Keywords::FLYING));
    game.move_object(aura, Zone::Graveyard);
    assert_eq!(stats(&game, flyer), (5, 5));
    assert!(game.keywords(flyer).contains(Keywords::FLYING));
}

#[test]
fn submersible_crews_and_draws_on_combat_damage_to_a_planeswalker() {
    let player = Player::P0;
    let mut game = scenario(player);
    let vehicle = put(&mut game, player, "Silent Submersible", Zone::Battlefield);
    let pilot = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let opponent = put(
        &mut game,
        player.other(),
        "Ajani, Strength of the Pride",
        Zone::Battlefield,
    );
    game.add_counter(opponent, CounterKind::Loyalty, 5);
    assert!(!game.is_creature(vehicle));
    activate(&mut game, vehicle);
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    let object = game.object_ref(pilot);
    act(&mut game, Action::ChooseCrewer { object });
    act(&mut game, Action::FinishCrew);
    settle(&mut game);
    assert!(game.object_view(pilot).tapped);
    assert!(game.is_creature(vehicle));
    assert_eq!(stats(&game, vehicle), (2, 3));
    game.apply_damage_batch(&[DamageEvent {
        source: game.damage_source(vehicle),
        target: Target::Card(opponent),
        amount: 2,
        combat: true,
        preventable: true,
    }]);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.counter_count(opponent, CounterKind::Loyalty), 3);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
}

#[test]
fn blue_cast_triggers_count_type_and_actual_spell_ordinal() {
    let player = Player::P0;
    let mut game = scenario(player);
    let strix = put(&mut game, player, "Sky Theater Strix", Zone::Battlefield);
    let drake = put(&mut game, player, "Thunder Drake", Zone::Battlefield);
    let naga = cast_card(&mut game, player, "Naga Eternal");
    settle(&mut game);
    assert_eq!(stats(&game, naga), (3, 2));
    assert!(game.has_subtype(naga, "Zombie") && game.has_subtype(naga, "Snake"));
    assert_eq!(game.keywords(naga), Keywords::NONE);
    assert_eq!(stats(&game, strix), (1, 2));
    assert_eq!(stats(&game, drake), (2, 3));
    assert!(game.keywords(strix).contains(Keywords::FLYING));
    assert!(game.keywords(drake).contains(Keywords::FLYING));

    for (spells, power) in [(2, 2), (3, 3)] {
        cast_card(&mut game, player, "Divination");
        if spells == 2 {
            choose(&mut game, |action| {
                matches!(action, Action::PutTrigger { .. })
            });
        }
        settle(&mut game);
        assert_eq!(stats(&game, strix), (power, 2));
        assert_eq!(stats(&game, drake), (3, 4));
    }
}

#[test]
fn stealth_twice_grows_only_own_creature_and_totally_lost_puts_on_top() {
    let player = Player::P1;
    let mut game = scenario(player);
    let own = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let land = put(&mut game, player.other(), "Forest", Zone::Battlefield);
    let mission = put(&mut game, player, "Stealth Mission", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: mission });
    reject(&mut game, target(enemy));
    act(&mut game, target(own));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(own, CounterKind::PlusOne), 2);
    assert!(game.keywords(own).contains(Keywords::CANT_BE_BLOCKED));

    let lost = put(&mut game, player, "Totally Lost", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: lost });
    reject(&mut game, target(land));
    act(&mut game, target(enemy));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.top_library_card(player.other()), Some(enemy));
}

#[test]
fn tamiyo_scries_four_before_drawing_the_chosen_two() {
    let player = Player::P0;
    let mut game = scenario(player);
    let top = [0; 4].map(|_| put(&mut game, player, "Island", Zone::Library));
    cast_card(&mut game, player, "Tamiyo's Epiphany");
    pass_pair(&mut game);
    assert_eq!(
        game.observe(player).library_choice.unwrap().remaining.len(),
        4
    );
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);
    for (index, card) in top.into_iter().enumerate() {
        let destination = if index % 2 == 0 {
            LibraryDestination::Top
        } else {
            LibraryDestination::Bottom
        };
        act(&mut game, Action::ArrangeLibrary { card, destination });
    }
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 2);
    for (index, card) in top.into_iter().enumerate() {
        assert_eq!(
            game.object_view(card).zone,
            if index % 2 == 0 {
                Zone::Hand
            } else {
                Zone::Library
            }
        );
    }
}
