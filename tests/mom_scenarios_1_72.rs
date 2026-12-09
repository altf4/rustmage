//! March of the Machine scenarios for collector numbers 1 through 72.

mod support;

use rustmage as _;
use rustmage_core::{cards::*, engine::*};
use support::*;

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn activate_first(game: &mut Game, source: CardId) {
    choose(game, |action| {
        matches!(action, Action::Activate { card, ability: 0, .. }
            | Action::AnnounceActivate { card, ability: 0, .. } if *card == source)
    });
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn named_token(game: &Game, name: &str) -> Vec<CardId> {
    let token = Card::from_name(name).unwrap();
    game.state
        .objects
        .iter()
        .enumerate()
        .filter(|(_, object)| object.zone == Zone::Battlefield && object.card == token)
        .map(|(id, _)| id as CardId)
        .collect()
}

fn order_own_triggers(game: &mut Game) {
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(game, |action| matches!(action, Action::PutTrigger { .. }));
    }
}

#[test]
fn aerial_boost_and_meeting_of_minds_use_actual_convoke_payments() {
    use rustmage_core::engine::convoke::ConvokeContribution;

    let player = Player::P0;
    let mut game = scenario(player);
    let lion = put(&mut game, player, "Savannah Lions", Zone::Battlefield);
    let scout = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let target = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    let aerial = put(&mut game, player, "Aerial Boost", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: aerial });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    act(&mut game, Action::BeginConvoke);
    let object = game.object_ref(lion);
    act(
        &mut game,
        Action::ChooseConvoker {
            object,
            contribution: ConvokeContribution::White,
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert!(game.object_view(lion).tapped);
    assert_eq!(stats(&game, target), (5, 5));
    assert!(game.keywords(target).contains(Keywords::FLYING));

    let meeting = put(&mut game, player, "Meeting of Minds", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: meeting });
    act(&mut game, Action::BeginConvoke);
    let object = game.object_ref(scout);
    act(
        &mut game,
        Action::ChooseConvoker {
            object,
            contribution: ConvokeContribution::Generic,
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert!(game.object_view(scout).tapped);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 2);
}

#[test]
fn printed_combat_abilities_and_the_coalition_token_are_present() {
    let player = Player::P1;
    let mut game = scenario(player);
    for (name, power, toughness, keyword) in [
        ("Alabaster Host Sanctifier", 2, 2, Keywords::LIFELINK),
        ("Kithkin Billyrider", 1, 3, Keywords::DOUBLE_STRIKE),
        ("Knight of the New Coalition", 2, 2, Keywords::VIGILANCE),
    ] {
        let card = put(&mut game, player, name, Zone::Hand);
        cast(&mut game, card, None);
        settle(&mut game);
        assert_eq!(stats(&game, card), (power, toughness));
        assert!(game.keywords(card).contains(keyword), "{name}");
    }
    let knights = named_token(&game, "@token/mom-knight-vigilance");
    assert_eq!(knights.len(), 1);
    assert_eq!(stats(&game, knights[0]), (2, 2));
    assert!(game.keywords(knights[0]).contains(Keywords::VIGILANCE));
    assert_eq!(game.object_view(knights[0]).colors, 3);
}

#[test]
fn inspired_charge_and_sigiled_sentinel_grant_only_their_frozen_recipients() {
    let player = Player::P0;
    let mut game = scenario(player);
    let recipient = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let opponent = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let charge = put(&mut game, player, "Inspired Charge", Zone::Hand);
    cast(&mut game, charge, None);
    settle(&mut game);
    let late = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    assert_eq!(stats(&game, recipient), (4, 3));
    assert_eq!(stats(&game, opponent), (2, 2));
    assert_eq!(stats(&game, late), (2, 2));

    let sentinel = put(&mut game, player, "Sigiled Sentinel", Zone::Hand);
    cast(&mut game, sentinel, None);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(opponent),
        },
    );
    settle(&mut game);
    assert_eq!(game.counter_count(opponent, CounterKind::PlusOne), 1);
    assert!(game.keywords(opponent).contains(Keywords::VIGILANCE));
    assert!(game.keywords(sentinel).contains(Keywords::VIGILANCE));
    assert_eq!(stats(&game, sentinel), (2, 2));
}

#[test]
fn incubators_enter_with_counters_and_awakening_sees_the_transformed_subtype() {
    let player = Player::P0;
    let mut game = scenario(player);
    let awakening = put(&mut game, player, "Phyrexian Awakening", Zone::Hand);
    cast(&mut game, awakening, None);
    settle(&mut game);
    let incubator = named_token(&game, "@token/incubator")[0];
    assert_eq!(game.counter_count(incubator, CounterKind::PlusOne), 4);
    assert!(!game.keywords(incubator).contains(Keywords::VIGILANCE));
    activate_first(&mut game, incubator);
    settle(&mut game);
    assert!(game.object_view(incubator).has_subtype("Phyrexian"));
    assert!(game.keywords(incubator).contains(Keywords::VIGILANCE));
    assert_eq!(stats(&game, incubator), (4, 4));

    let defector = put(&mut game, player, "Infected Defector", Zone::Hand);
    cast(&mut game, defector, None);
    settle(&mut game);
    assert!(game.keywords(defector).contains(Keywords::VIGILANCE));
    game.move_object(defector, Zone::Graveyard);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(named_token(&game, "@token/incubator").len(), 1);

    let eyes = put(&mut game, player, "Eyes of Gitaxias", Zone::Hand);
    cast(&mut game, eyes, None);
    settle(&mut game);
    let incubators = named_token(&game, "@token/incubator");
    assert_eq!(incubators.len(), 2);
    for token in incubators {
        assert_eq!(game.counter_count(token, CounterKind::PlusOne), 3);
    }
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
}

#[test]
fn monastery_mentor_and_its_tokens_have_independent_prowess() {
    let player = Player::P1;
    let mut game = scenario(player);
    let mentor = put(&mut game, player, "Monastery Mentor", Zone::Hand);
    cast(&mut game, mentor, None);
    settle(&mut game);
    let mut first_token = None;
    for count in 1..=2 {
        let spell = put(&mut game, player, "Divination", Zone::Hand);
        cast(&mut game, spell, None);
        order_own_triggers(&mut game);
        settle(&mut game);
        let monks = named_token(&game, "@token/tdm-monk-prowess");
        assert_eq!(monks.len(), count);
        assert_eq!(stats(&game, mentor), (2 + count as i128, 2 + count as i128));
        if let Some(monastery_token) = first_token {
            assert_eq!(stats(&game, monastery_token), (2, 2));
            assert_eq!(stats(&game, monks[1]), (1, 1));
        } else {
            assert_eq!(stats(&game, monks[0]), (1, 1));
            first_token = Some(monks[0]);
        }
    }
}

#[test]
fn hawker_funds_analysts_activation_but_not_spells() {
    let player = Player::P0;
    let mut game = scenario(player);
    let hawker = put(&mut game, player, "Omen Hawker", Zone::Battlefield);
    let analyst = put(&mut game, player, "Furtive Analyst", Zone::Battlefield);
    let candidate = put(&mut game, player, "Opt", Zone::Hand);
    let discard = put(&mut game, player, "Forest", Zone::Hand);
    let drawn = put(&mut game, player, "Shock", Zone::Library);
    game.state.players[player.index()].mana = [0; 6];
    assert!(game.keywords(analyst).contains(Keywords::VIGILANCE));
    choose(&mut game, |action| {
        matches!(action, Action::ActivateMana { card, ability: 0, production, .. }
            if *card == hawker && *production == [0, 1, 0, 0, 0, 1])
    });
    assert!(game.object_view(hawker).tapped);
    assert_eq!(game.state.players[player.index()].mana, [0, 1, 0, 0, 0, 1]);
    reject(&mut game, Action::AnnounceCast { card: candidate });
    activate_first(&mut game, analyst);
    pass_pair(&mut game);
    assert_eq!(game.object_view(drawn).zone, Zone::Hand);
    act(&mut game, Action::Discard { card: discard });
    settle(&mut game);
    assert!(game.object_view(analyst).tapped);
    assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
}

#[test]
fn surge_of_salvation_shields_red_damage_but_preserves_live_creature_relation() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let existing = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let surge = put(&mut game, player, "Surge of Salvation", Zone::Hand);
    cast(&mut game, surge, None);
    settle(&mut game);
    assert!(game.state.players[player.index()].hexproof_until_end_turn);
    assert!(game.keywords(existing).contains(Keywords::HEXPROOF));

    let late = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    assert!(!game.keywords(late).contains(Keywords::HEXPROOF));
    let red = put(&mut game, opponent, "Shock", Zone::Hand);
    act(&mut game, Action::Pass);
    cast(&mut game, red, Some(Target::Card(late)));
    settle(&mut game);
    assert_eq!(game.object_view(late).damage, 0);
    assert_eq!(game.observe(player).creature_damage_shields.len(), 1);
}

#[test]
fn moment_of_truth_commits_a_private_choice_in_each_destination_order() {
    let player = Player::P1;
    let mut game = scenario(player);
    let lower = put(&mut game, player, "Forest", Zone::Library);
    let bottom = put(&mut game, player, "Shock", Zone::Library);
    let hand = put(&mut game, player, "Negate", Zone::Library);
    let graveyard = put(&mut game, player, "Disenchant", Zone::Library);
    let moment = put(&mut game, player, "Moment of Truth", Zone::Hand);
    cast(&mut game, moment, None);
    pass_pair(&mut game);
    reject(&mut game, Action::SelectLibrary { card: lower });
    assert!(game.observe(player.other()).library_selection.is_none());
    act(&mut game, Action::SelectLibrary { card: hand });
    act(&mut game, Action::FinishLibrarySelection);
    assert_eq!(game.object_view(hand).zone, Zone::Hand);
    assert!(game.observe(player.other()).library_selection.is_none());
    act(&mut game, Action::SelectLibrary { card: graveyard });
    act(&mut game, Action::FinishLibrarySelection);
    assert_eq!(game.object_view(graveyard).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].library[0], bottom);
}

fn attacker_step(game: &mut Game) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
}

fn cast_siege(game: &mut Game, player: Player, name: &str, defense: u64) -> CardId {
    let siege = put(game, player, name, Zone::Hand);
    cast(game, siege, None);
    pass_pair(game);
    assert_eq!(game.object_view(siege).zone, Zone::Battlefield);
    assert_eq!(game.counter_count(siege, CounterKind::Defense), defense);
    assert_eq!(
        game.battle_protector(game.object_ref(siege)),
        Some(player.other())
    );
    siege
}

fn defeat_siege(game: &mut Game, player: Player, siege: CardId) {
    while game.counter_count(siege, CounterKind::Defense) > 0 {
        let strike = put(game, player, "Lightning Strike", Zone::Hand);
        cast(game, strike, Some(Target::Card(siege)));
        pass_pair(game);
    }
    assert_eq!(
        game.state.stack.last().unwrap().kind,
        StackKind::SiegeDefeat
    );
    pass_pair(game);
    let object = game.object_ref(siege);
    act(
        game,
        Action::CastExiledDuringResolution {
            object,
            face: CastFace::Back,
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
    if matches!(game.state.pending, Pending::ResolutionCasts { .. }) {
        act(game, Action::FinishResolutionCasts);
    }
    settle(game);
}

#[test]
fn belenon_and_dominaria_resolve_and_cast_their_defeated_faces() {
    let player = Player::P0;
    let mut game = scenario(player);
    let friendly = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let opponent = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);

    let belenon = cast_siege(&mut game, player, "Invasion of Belenon", 5);
    settle(&mut game);
    let knights = named_token(&game, "@token/mom-knight-vigilance");
    assert_eq!(knights.len(), 1);
    assert_eq!(stats(&game, knights[0]), (2, 2));
    defeat_siege(&mut game, player, belenon);
    assert_eq!(game.object_view(belenon).name, "Belenon War Anthem");
    assert_eq!(stats(&game, friendly), (3, 3));
    assert_eq!(stats(&game, opponent), (2, 2));
    assert_eq!(stats(&game, knights[0]), (3, 3));

    let dominaria = cast_siege(&mut game, player, "Invasion of Dominaria", 5);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 24);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
    defeat_siege(&mut game, player, dominaria);
    assert_eq!(game.object_view(dominaria).name, "Serra Faithkeeper");
    assert_eq!(stats(&game, dominaria), (5, 5));
    assert!(
        game.keywords(dominaria)
            .contains(Keywords::FLYING.union(Keywords::VIGILANCE))
    );
}

#[test]
fn kamigawa_taps_and_stuns_an_opposing_permanent_and_its_back_draws_on_damage() {
    let player = Player::P1;
    let mut game = scenario(player);
    let affected = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let own = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let siege = cast_siege(&mut game, player, "Invasion of Kamigawa", 4);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(own),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(affected),
        },
    );
    settle(&mut game);
    assert!(game.object_view(affected).tapped);
    assert_eq!(game.counter_count(affected, CounterKind::Stun), 1);
    defeat_siege(&mut game, player, siege);
    assert_eq!(game.object_view(siege).name, "Rooftop Saboteurs");
    assert!(game.keywords(siege).contains(Keywords::FLYING));
    let source = game.damage_source(siege);
    game.apply_damage_batch(&[DamageEvent {
        source,
        target: Target::Player(player.other()),
        amount: 2,
        combat: true,
        preventable: true,
    }]);
    assert!(!game.advance_replacements(false));
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
}

#[test]
fn segovia_makes_two_krakens_then_grants_convoke_and_untaps_chosen_creatures() {
    use rustmage_core::engine::convoke::ConvokeContribution;

    let player = Player::P0;
    let mut game = scenario(player);
    let siege = cast_siege(&mut game, player, "Invasion of Segovia", 4);
    settle(&mut game);
    let krakens = named_token(&game, "@token/mom-kraken-trample");
    assert_eq!(krakens.len(), 2);
    for &kraken in &krakens {
        assert_eq!(stats(&game, kraken), (1, 1));
        assert!(game.keywords(kraken).contains(Keywords::TRAMPLE));
    }
    defeat_siege(&mut game, player, siege);
    assert_eq!(
        game.object_view(siege).name,
        "Caetus, Sea Tyrant of Segovia"
    );
    let draw = put(&mut game, player, "Divination", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: draw });
    act(&mut game, Action::BeginConvoke);
    for (card, contribution) in [
        (krakens[0], ConvokeContribution::Blue),
        (krakens[1], ConvokeContribution::Generic),
    ] {
        let object = game.object_ref(card);
        act(
            &mut game,
            Action::ChooseConvoker {
                object,
                contribution,
            },
        );
    }
    pay(&mut game);
    settle(&mut game);
    assert!(game.object_view(krakens[0]).tapped && game.object_view(krakens[1]).tapped);
    game.begin_step(Step::End);
    game.prepare_triggers();
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(krakens[0]),
        },
    );
    act(&mut game, Action::FinishTargets);
    settle(&mut game);
    assert!(!game.object_view(krakens[0]).tapped);
    assert!(game.object_view(krakens[1]).tapped);
}

#[test]
fn vryn_loots_and_the_ring_copies_a_permanent_spell_as_a_token() {
    let player = Player::P0;
    let mut game = scenario(player);
    let discarded = put(&mut game, player, "Forest", Zone::Hand);
    let siege = cast_siege(&mut game, player, "Invasion of Vryn", 4);
    pass_pair(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 3);
    act(&mut game, Action::Discard { card: discarded });
    settle(&mut game);
    assert_eq!(game.object_view(discarded).zone, Zone::Graveyard);
    defeat_siege(&mut game, player, siege);
    assert_eq!(game.object_view(siege).name, "Overloaded Mage-Ring");

    let permanent = put(&mut game, player, "Bear Cub", Zone::Hand);
    cast(&mut game, permanent, None);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: siege,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Spell(permanent),
        },
    );
    pay(&mut game);
    assert_eq!(game.object_view(siege).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.object_view(permanent).zone, Zone::Battlefield);
    assert_eq!(
        game.observe(player)
            .objects
            .iter()
            .filter(|object| {
                object.zone == Zone::Battlefield && object.name == "Bear Cub" && object.is_token()
            })
            .count(),
        1
    );
}

#[test]
fn phyrexian_transform_faces_use_the_correct_color_or_life_route() {
    for (name, reverse, generic, color, mana) in [
        (
            "Seraph of New Capenna",
            "Seraph of New Phyrexia",
            4,
            2,
            false,
        ),
        (
            "Sun-Blessed Guardian",
            "Furnace-Blessed Conqueror",
            5,
            3,
            false,
        ),
        ("Tarkir Duneshaper", "Burnished Dunestomper", 4, 4, true),
        ("Captive Weird", "Compleated Conjurer", 3, 3, true),
        (
            "Order of the Mirror",
            "Order of the Alabaster Host",
            3,
            0,
            false,
        ),
    ] {
        let player = Player::P0;
        let mut game = scenario(player);
        let source = put(&mut game, player, name, Zone::Battlefield);
        let front = game.object_ref(source);
        let top = put(&mut game, player, "Forest", Zone::Library);
        let mut payment = [0; 6];
        payment[5] = generic;
        payment[color] = u32::from(mana);
        game.state.players[player.index()].mana = payment;
        act(
            &mut game,
            Action::AnnounceActivate {
                card: source,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        if game
            .legal_actions()
            .iter()
            .any(|action| matches!(action, Action::ChooseActivationCost { .. }))
        {
            let route = if mana {
                ActivationCostRoute::Printed
            } else {
                ActivationCostRoute::PhyrexianLife
            };
            let cost = game
                .observe(player)
                .cost_choices
                .iter()
                .find(|choice| choice.activation_route == Some(route))
                .unwrap()
                .index;
            act(&mut game, Action::ChooseActivationCost { cost });
        }
        act(&mut game, Action::PayCosts { payment });
        settle(&mut game);
        assert_eq!(game.object_ref(source), front);
        assert_eq!(game.object_view(source).name, reverse);
        assert_eq!(
            game.state.players[player.index()].life,
            if mana { 20 } else { 18 }
        );
        assert_eq!(game.state.players[player.index()].mana, [0; 6]);
        if name == "Captive Weird" {
            assert_eq!(game.object_view(top).zone, Zone::Exile);
            assert!(
                game.legal_actions()
                    .contains(&Action::PlayLand { card: top })
            );
        }
        if name == "Tarkir Duneshaper" {
            assert!(game.keywords(source).contains(Keywords::TRAMPLE));
            assert_eq!(stats(&game, source), (4, 3));
        }
    }
}

#[test]
fn seraphs_attack_sacrifices_another_permanent_and_order_shrinks_each_blocker() {
    let player = Player::P0;
    let mut game = scenario(player);
    let seraph = put(
        &mut game,
        player,
        "Seraph of New Phyrexia",
        Zone::Battlefield,
    );
    let artifact = put(&mut game, player, "Short Bow", Zone::Battlefield);
    let order = put(
        &mut game,
        player,
        "Order of the Alabaster Host",
        Zone::Battlefield,
    );
    let blockers = [(); 2].map(|_| put(&mut game, player.other(), "Hill Giant", Zone::Battlefield));
    attacker_step(&mut game);
    for card in [seraph, order] {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);
    pass_pair(&mut game);
    let artifact = game.object_ref(artifact);
    act(&mut game, Action::Sacrifice { object: artifact });
    settle(&mut game);
    assert_eq!(game.object_view(artifact.card).zone, Zone::Graveyard);
    assert!(game.keywords(seraph).contains(Keywords::FLYING));
    assert_eq!(stats(&game, seraph), (5, 4));
    pass_pair(&mut game);
    for blocker in blockers {
        act(
            &mut game,
            Action::Block {
                blocker,
                attacker: order,
            },
        );
    }
    act(&mut game, Action::FinishBlockers);
    order_own_triggers(&mut game);
    settle(&mut game);
    for blocker in blockers {
        assert_eq!(stats(&game, blocker), (2, 2));
    }
}

#[test]
fn furnace_copy_enters_attacking_keeps_exact_counters_and_is_sacrificed() {
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(
        &mut game,
        player,
        "Furnace-Blessed Conqueror",
        Zone::Battlefield,
    );
    game.add_counter(source, CounterKind::PlusOne, 2);
    attacker_step(&mut game);
    act(&mut game, Action::Attack { card: source });
    act(&mut game, Action::FinishAttackers);
    pass_pair(&mut game);
    if let Some(action) = game
        .legal_actions()
        .into_iter()
        .find(|action| matches!(action, Action::ChooseEntryAttackingDefender { .. }))
    {
        act(&mut game, action);
    }
    settle(&mut game);
    let token = game
        .observe(player)
        .objects
        .into_iter()
        .find(|object| {
            object.zone == Zone::Battlefield
                && object.is_token()
                && object.name == "Furnace-Blessed Conqueror"
        })
        .unwrap();
    assert!(token.tapped);
    assert!(
        game.state
            .attackers
            .iter()
            .any(|attacker| attacker.card == token.id)
    );
    assert_eq!(game.counter_count(token.id, CounterKind::PlusOne), 2);
    assert_eq!(stats(&game, token.id), (5, 5));
    game.begin_step(Step::End);
    game.prepare_triggers();
    settle(&mut game);
    assert_ne!(game.object_view(token.id).zone, Zone::Battlefield);
    assert_eq!(game.object_view(source).zone, Zone::Battlefield);
}

fn cast_backup(game: &mut Game, player: Player, name: &str, recipient: CardId) -> CardId {
    let source = put(game, player, name, Zone::Hand);
    cast(game, source, None);
    pass_pair(game);
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(recipient),
        },
    );
    settle(game);
    source
}

#[test]
fn backup_grants_keyword_sets_and_the_duelist_draws_only_once() {
    let player = Player::P0;
    let mut game = scenario(player);
    let recipient = put(&mut game, player, "Dusk Legion Duelist", Zone::Battlefield);
    assert!(game.keywords(recipient).contains(Keywords::VIGILANCE));

    let valkyrie = cast_backup(&mut game, player, "Boon-Bringer Valkyrie", recipient);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
    assert_eq!(game.counter_count(recipient, CounterKind::PlusOne), 1);
    for keyword in [Keywords::FLYING, Keywords::FIRST_STRIKE, Keywords::LIFELINK] {
        assert!(game.keywords(valkyrie).contains(keyword));
        assert!(game.keywords(recipient).contains(keyword));
    }

    let scout = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let aeronaut = cast_backup(&mut game, player, "Golden-Scale Aeronaut", scout);
    assert!(game.keywords(aeronaut).contains(Keywords::FLYING));
    assert!(game.keywords(scout).contains(Keywords::FLYING));
    assert_eq!(game.counter_count(scout, CounterKind::PlusOne), 1);

    let intervention = put(&mut game, player, "Angelic Intervention", Zone::Hand);
    cast(&mut game, intervention, Some(Target::Card(recipient)));
    pass_pair(&mut game);
    act(&mut game, Action::ChooseKeyword { index: 5 });
    settle(&mut game);
    assert!(
        game.keywords(recipient)
            .contains(Keywords::PROTECTION_COLORLESS)
    );
    assert_eq!(game.counter_count(recipient, CounterKind::PlusOne), 2);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
}

#[test]
fn intervention_can_protect_a_planeswalker_without_adding_a_counter() {
    let player = Player::P0;
    let mut game = scenario(player);
    let walker = put(&mut game, player, "Ajani, Caller of the Pride", Zone::Hand);
    cast(&mut game, walker, None);
    settle(&mut game);

    let intervention = put(&mut game, player, "Angelic Intervention", Zone::Hand);
    cast(&mut game, intervention, Some(Target::Card(walker)));
    pass_pair(&mut game);
    for index in 0..6 {
        assert!(
            game.legal_actions()
                .contains(&Action::ChooseKeyword { index })
        );
    }
    act(&mut game, Action::ChooseKeyword { index: 3 });
    settle(&mut game);
    assert!(game.keywords(walker).contains(Keywords::PROTECTION_RED));
    assert_eq!(game.counter_count(walker, CounterKind::PlusOne), 0);
}

#[test]
fn backup_can_lend_attack_and_death_triggers_to_another_creature() {
    let player = Player::P0;
    let mut game = scenario(player);
    let recipient = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let heir = put(&mut game, player, "Savannah Lions", Zone::Battlefield);
    let opposing_creature = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    let opposing_artifact = put(&mut game, player.other(), "Candy Trail", Zone::Battlefield);
    cast_backup(&mut game, player, "Bola Slinger", recipient);
    cast_backup(&mut game, player, "Enduring Bondwarden", recipient);

    attacker_step(&mut game);
    act(&mut game, Action::Attack { card: recipient });
    act(&mut game, Action::FinishAttackers);
    assert!(game.legal_actions().contains(&Action::ChooseTarget {
        target: Target::Card(opposing_creature),
    }));
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(opposing_artifact),
        },
    );
    settle(&mut game);
    assert!(game.object_view(opposing_artifact).tapped);

    let destroy = put(&mut game, player, "Murder", Zone::Hand);
    cast(&mut game, destroy, Some(Target::Card(recipient)));
    pass_pair(&mut game);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(heir),
        },
    );
    settle(&mut game);
    assert_eq!(game.object_view(recipient).zone, Zone::Graveyard);
    assert_eq!(game.counter_count(heir, CounterKind::PlusOne), 2);
}

#[test]
fn knight_entries_wake_the_cavalier_and_grow_the_lancer() {
    let player = Player::P0;
    let mut game = scenario(player);
    let cavalier = put(&mut game, player, "Swordsworn Cavalier", Zone::Hand);
    cast(&mut game, cavalier, None);
    settle(&mut game);
    assert!(!game.keywords(cavalier).contains(Keywords::FIRST_STRIKE));

    let lancer = put(&mut game, player, "Zhalfirin Lancer", Zone::Hand);
    cast(&mut game, lancer, None);
    settle(&mut game);
    assert!(game.keywords(cavalier).contains(Keywords::FIRST_STRIKE));
    assert_eq!(stats(&game, lancer), (3, 3));

    let knight = put(&mut game, player, "Knight of the New Coalition", Zone::Hand);
    cast(&mut game, knight, None);
    pass_pair(&mut game);
    order_own_triggers(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, lancer), (5, 5));
    assert!(game.keywords(lancer).contains(Keywords::VIGILANCE));
}

#[test]
fn tiller_triggers_for_targets_on_the_battlefield_and_skips_players() {
    let player = Player::P0;
    let mut game = scenario(player);
    let tiller = put(&mut game, player, "Tiller of Flesh", Zone::Battlefield);
    let strike = put(&mut game, player, "Lightning Strike", Zone::Hand);
    cast(&mut game, strike, Some(Target::Player(player.other())));
    settle(&mut game);
    assert!(named_token(&game, "@token/incubator").is_empty());

    let strike = put(&mut game, player, "Lightning Strike", Zone::Hand);
    cast(&mut game, strike, Some(Target::Card(tiller)));
    pass_pair(&mut game);
    let tokens = named_token(&game, "@token/incubator");
    assert_eq!(tokens.len(), 1);
    assert_eq!(game.counter_count(tokens[0], CounterKind::PlusOne), 2);
    assert_eq!(game.object_view(tiller).damage, 0);
    settle(&mut game);
    assert_eq!(game.object_view(tiller).damage, 3);
}

#[test]
fn cut_short_targets_tapped_creatures_and_activated_planeswalkers() {
    let player = Player::P1;
    let mut game = scenario(player.other());
    let walker = put(
        &mut game,
        player.other(),
        "Ajani, Caller of the Pride",
        Zone::Hand,
    );
    cast(&mut game, walker, None);
    settle(&mut game);
    let untouched = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let attacker = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);

    choose(&mut game, |action| {
        matches!(action, Action::Activate { card, ability: 0, .. }
        | Action::AnnounceActivate { card, ability: 0, .. } if *card == walker)
    });
    if game.legal_actions().contains(&Action::ChooseTarget {
        target: Target::Card(attacker),
    }) {
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(attacker),
            },
        );
    }
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    settle(&mut game);

    attacker_step(&mut game);
    act(&mut game, Action::Attack { card: attacker });
    act(&mut game, Action::FinishAttackers);
    act(&mut game, Action::Pass);
    let spell = put(&mut game, player, "Cut Short", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    let legal = game.legal_actions();
    for target in [walker, attacker] {
        assert!(legal.contains(&Action::ChooseTarget {
            target: Target::Card(target)
        }));
    }
    assert!(!legal.contains(&Action::ChooseTarget {
        target: Target::Card(untouched)
    }));
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(walker),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(walker).zone, Zone::Graveyard);
}

#[test]
fn exarch_and_skywarden_transform_exact_incubators_for_the_inquisitor() {
    let player = Player::P0;
    let mut game = scenario(player);
    let inquisitor = put(&mut game, player, "Norn's Inquisitor", Zone::Hand);
    cast(&mut game, inquisitor, None);
    settle(&mut game);
    let first = named_token(&game, "@token/incubator")[0];
    assert_eq!(game.counter_count(first, CounterKind::PlusOne), 2);

    let exarch = put(&mut game, player, "Progenitor Exarch", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: exarch });
    act(&mut game, Action::ChooseX { value: 2 });
    pay(&mut game);
    settle(&mut game);
    let tokens = named_token(&game, "@token/incubator");
    assert_eq!(tokens.len(), 3);
    for &token in &tokens[1..] {
        assert_eq!(game.counter_count(token, CounterKind::PlusOne), 3);
    }

    game.state.objects[exarch as usize].summoning_sick = false;
    choose(
        &mut game,
        |action| matches!(action, Action::AnnounceActivate { card, ability: 0, .. } if *card == exarch),
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(first),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    settle(&mut game);
    assert!(game.object_view(exarch).tapped);
    assert!(game.object_view(first).has_subtype("Phyrexian"));
    assert_eq!(game.counter_count(first, CounterKind::PlusOne), 3);

    let skywarden = put(&mut game, player, "Attentive Skywarden", Zone::Battlefield);
    assert!(game.keywords(skywarden).contains(Keywords::FLYING));
    attacker_step(&mut game);
    act(&mut game, Action::Attack { card: skywarden });
    act(&mut game, Action::FinishAttackers);
    pass_pair(&mut game);
    act(&mut game, Action::FinishBlockers);
    pass_pair(&mut game);
    assert!(game.legal_actions().contains(&Action::FinishTargets));
    assert!(!game.legal_actions().contains(&Action::ChooseTarget {
        target: Target::Card(first)
    }));
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(tokens[1]),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    settle(&mut game);
    assert_eq!(game.state.players[player.other().index()].life, 18);
    assert!(game.object_view(tokens[1]).has_subtype("Phyrexian"));
    assert_eq!(game.counter_count(tokens[1], CounterKind::PlusOne), 4);
    assert!(game.object_view(tokens[2]).has_subtype("Incubator"));
}

#[test]
fn knight_errant_uses_actual_convokers_for_a_private_six_card_choice() {
    use rustmage_core::engine::convoke::ConvokeContribution;
    let player = Player::P0;
    let mut game = scenario(player);
    let white = put(&mut game, player, "Savannah Lions", Zone::Battlefield);
    let generic = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let low = put(&mut game, player, "Savannah Lions", Zone::Library);
    let high = put(&mut game, player, "Hill Giant", Zone::Library);
    let wrong_type = put(&mut game, player, "Shock", Zone::Library);
    let knight = put(&mut game, player, "Knight-Errant of Eos", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: knight });
    act(&mut game, Action::BeginConvoke);
    for (card, contribution) in [
        (white, ConvokeContribution::White),
        (generic, ConvokeContribution::Generic),
    ] {
        let object = game.object_ref(card);
        act(
            &mut game,
            Action::ChooseConvoker {
                object,
                contribution,
            },
        );
    }
    pay(&mut game);
    pass_pair(&mut game);
    game.move_object(white, Zone::Graveyard);
    pass_pair(&mut game);
    let look = game.observe(player).library_selection.unwrap();
    assert_eq!(look.remaining.len(), 6);
    assert!(game.observe(player.other()).library_selection.is_none());
    reject(&mut game, Action::SelectLibrary { card: high });
    reject(&mut game, Action::SelectLibrary { card: wrong_type });
    let rng = game.state.rng;
    act(&mut game, Action::SelectLibrary { card: low });
    act(&mut game, Action::FinishLibrarySelection);
    assert_eq!(game.object_view(low).zone, Zone::Hand);
    assert_ne!(game.state.rng, rng);
}

#[test]
fn guardian_delays_a_blink_but_scrollshift_can_return_a_target_immediately() {
    let player = Player::P0;
    let mut game = scenario(player);
    let artifact = put(&mut game, player, "Short Bow", Zone::Battlefield);
    let guardian = put(&mut game, player, "Guardian of Ghirapur", Zone::Hand);
    cast(&mut game, guardian, None);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(guardian),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(artifact),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    settle(&mut game);
    assert_eq!(game.object_view(artifact).zone, Zone::Exile);
    game.move_object(guardian, Zone::Graveyard);
    game.begin_step(Step::End);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.object_view(artifact).zone, Zone::Battlefield);

    let before = game.object_ref(artifact);
    let shift = put(&mut game, player, "Scrollshift", Zone::Hand);
    cast(&mut game, shift, Some(Target::Card(artifact)));
    settle(&mut game);
    assert_eq!(game.object_view(artifact).zone, Zone::Battlefield);
    assert_ne!(game.object_ref(artifact), before);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);

    let shift = put(&mut game, player, "Scrollshift", Zone::Hand);
    cast(&mut game, shift, None);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 2);
}

#[test]
fn seals_ward_and_linked_exile_are_independent() {
    let player = Player::P0;
    let mut game = scenario(player);
    let target = put(&mut game, player.other(), "Candy Trail", Zone::Battlefield);
    let seal = put(&mut game, player, "Seal from Existence", Zone::Hand);
    cast(&mut game, seal, None);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    settle(&mut game);
    assert_eq!(game.object_view(target).zone, Zone::Exile);

    act(&mut game, Action::Pass);
    let disenchant = put(&mut game, player.other(), "Disenchant", Zone::Hand);
    cast(&mut game, disenchant, Some(Target::Card(seal)));
    pass_pair(&mut game);
    act(&mut game, Action::DeclineResolutionMana);
    settle(&mut game);
    assert_eq!(game.object_view(seal).zone, Zone::Battlefield);
    assert_eq!(game.object_view(target).zone, Zone::Exile);
    game.move_object(seal, Zone::Graveyard);
    assert_eq!(game.object_view(target).zone, Zone::Battlefield);
}

#[test]
fn intercessor_can_cycle_for_a_nonbasic_plains_or_link_a_creature_exile() {
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Alabaster Host Intercessor", Zone::Hand);
    let plains = put(&mut game, player, "Sacred Foundry", Zone::Library);
    let forest = put(&mut game, player, "Forest", Zone::Library);
    let creature = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let mut cycling = game.clone();
    activate_first(&mut cycling, source);
    pass_pair(&mut cycling);
    reject(&mut cycling, Action::ChooseSearch { card: forest });
    act(&mut cycling, Action::ChooseSearch { card: plains });
    act(&mut cycling, Action::FinishSearch);
    settle(&mut cycling);
    assert_eq!(cycling.object_view(source).zone, Zone::Graveyard);
    assert_eq!(cycling.object_view(plains).zone, Zone::Hand);
    assert!(
        cycling
            .observe(player.other())
            .known_hand
            .contains(&cycling.object_ref(plains))
    );

    cast(&mut game, source, None);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(creature),
        },
    );
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Exile);
    game.move_object(source, Zone::Graveyard);
    assert_eq!(game.object_view(creature).zone, Zone::Battlefield);
}

#[test]
fn halberds_attachment_is_live_and_grasp_disables_its_equip() {
    let player = Player::P0;
    let mut game = scenario(player);
    let creature = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let halberd = put(&mut game, player, "Kor Halberd", Zone::Hand);
    cast(&mut game, halberd, None);
    settle(&mut game);
    let equip = |action: &Action| {
        matches!(action, Action::Activate { card, ability: 0, .. }
        | Action::AnnounceActivate { card, ability: 0, .. } if *card == halberd)
    };
    choose(&mut game, equip);
    if game.legal_actions().contains(&Action::ChooseTarget {
        target: Target::Card(creature),
    }) {
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(creature),
            },
        );
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    settle(&mut game);
    assert_eq!(stats(&game, creature), (3, 3));
    assert!(game.keywords(creature).contains(Keywords::VIGILANCE));
    let grasp = put(&mut game, player, "Realmbreaker's Grasp", Zone::Hand);
    cast(&mut game, grasp, Some(Target::Card(halberd)));
    settle(&mut game);
    assert!(!game.legal_actions().iter().any(equip));
    assert_eq!(stats(&game, creature), (3, 3));

    let rock = put(&mut game, player, "The Mind Stone", Zone::Battlefield);
    let grasp = put(&mut game, player, "Realmbreaker's Grasp", Zone::Hand);
    cast(&mut game, grasp, Some(Target::Card(rock)));
    settle(&mut game);
    choose(&mut game, |action| {
        matches!(
            action, Action::TapMana { card } | Action::ActivateMana { card, .. } if *card == rock
        )
    });
    assert!(game.object_view(rock).tapped);

    let grasp = put(&mut game, player, "Realmbreaker's Grasp", Zone::Hand);
    cast(&mut game, grasp, Some(Target::Card(creature)));
    settle(&mut game);
    attacker_step(&mut game);
    reject(&mut game, Action::Attack { card: creature });
    game.move_object(grasp, Zone::Graveyard);
    assert!(
        game.legal_actions()
            .contains(&Action::Attack { card: creature })
    );
}

#[test]
fn censor_consults_earlier_casts_and_taps_new_nonphyrexian_creatures() {
    let player = Player::P0;
    let mut game = scenario(player);
    let old_creature = put(&mut game, player, "Bear Cub", Zone::Hand);
    cast(&mut game, old_creature, None);
    settle(&mut game);
    assert!(!game.object_view(old_creature).tapped);
    let censor = put(&mut game, player, "Phyrexian Censor", Zone::Hand);
    cast(&mut game, censor, None);
    settle(&mut game);
    assert!(!game.object_view(censor).tapped);
    let forbidden = put(&mut game, player, "Opt", Zone::Hand);
    reject(&mut game, Action::AnnounceCast { card: forbidden });

    let valid = put(&mut game, player, "Alabaster Host Sanctifier", Zone::Hand);
    cast(&mut game, valid, None);
    settle(&mut game);
    assert!(!game.object_view(valid).tapped);

    let player = player.other();
    let mut game = scenario(player);
    put(
        &mut game,
        player.other(),
        "Phyrexian Censor",
        Zone::Battlefield,
    );
    let new_creature = put(&mut game, player, "Bear Cub", Zone::Hand);
    cast(&mut game, new_creature, None);
    settle(&mut game);
    assert!(game.object_view(new_creature).tapped);
}

#[test]
fn sunfall_incubates_the_creatures_exiled_and_still_incubates_at_zero() {
    let player = Player::P0;
    let mut game = scenario(player);
    let creatures =
        [player, player.other()].map(|owner| put(&mut game, owner, "Bear Cub", Zone::Battlefield));
    let artifact = put(&mut game, player.other(), "Candy Trail", Zone::Battlefield);
    let sweep = put(&mut game, player, "Sunfall", Zone::Hand);
    cast(&mut game, sweep, None);
    settle(&mut game);
    assert_eq!(
        game.counter_count(
            named_token(&game, "@token/incubator")[0],
            CounterKind::PlusOne
        ),
        2
    );
    for creature in creatures {
        assert_eq!(game.object_view(creature).zone, Zone::Exile);
    }
    assert_eq!(game.object_view(artifact).zone, Zone::Battlefield);

    let sweep = put(&mut game, player, "Sunfall", Zone::Hand);
    cast(&mut game, sweep, None);
    settle(&mut game);
    let tokens = named_token(&game, "@token/incubator");
    assert_eq!(tokens.len(), 2);
    assert_eq!(game.counter_count(tokens[1], CounterKind::PlusOne), 0);
}

#[test]
fn assimilate_essence_targets_a_battle_and_incubates_only_when_paid() {
    let opponent = Player::P0;
    let player = opponent.other();
    let mut game = scenario(opponent);
    let battle = put(&mut game, opponent, "Invasion of Belenon", Zone::Hand);
    cast(&mut game, battle, None);
    act(&mut game, Action::Pass);
    let response = put(&mut game, player, "Assimilate Essence", Zone::Hand);
    cast(&mut game, response, Some(Target::Spell(battle)));
    pass_pair(&mut game);

    let mut declined = game.clone();
    act(&mut declined, Action::DeclineResolutionMana);
    settle(&mut declined);
    assert_eq!(declined.object_view(battle).zone, Zone::Graveyard);
    assert!(named_token(&declined, "@token/incubator").is_empty());

    choose(&mut game, |action| {
        matches!(action, Action::PayResolutionMana { .. })
    });
    settle(&mut game);
    assert_eq!(game.object_view(battle).zone, Zone::Battlefield);
    let token = named_token(&game, "@token/incubator")[0];
    assert_eq!(game.object_view(token).controller, player);
    assert_eq!(game.counter_count(token, CounterKind::PlusOne), 2);
}

#[test]
fn equation_and_seedshark_use_the_paid_spells_actual_x_mana_value() {
    let opponent = Player::P0;
    let player = opponent.other();
    let mut game = scenario(opponent);
    let shark = put(
        &mut game,
        opponent,
        "Chrome Host Seedshark",
        Zone::Battlefield,
    );
    assert!(game.keywords(shark).contains(Keywords::FLYING));
    let target = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let spell = put(&mut game, opponent, "Devastating Onslaught", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    act(&mut game, Action::ChooseX { value: 2 });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    pay(&mut game);
    pass_pair(&mut game);
    let token = named_token(&game, "@token/incubator")[0];
    assert_eq!(game.counter_count(token, CounterKind::PlusOne), 5);

    act(&mut game, Action::Pass);
    let response = put(&mut game, player, "Change the Equation", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: response });
    reject(&mut game, Action::ChooseMode { mode: 0 });
    act(&mut game, Action::ChooseMode { mode: 1 });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Spell(spell),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
    assert_eq!(game.counter_count(token, CounterKind::PlusOne), 5);

    let mut game = scenario(opponent);
    let opt = put(&mut game, opponent, "Opt", Zone::Hand);
    cast(&mut game, opt, None);
    act(&mut game, Action::Pass);
    let response = put(&mut game, player, "Change the Equation", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: response });
    reject(&mut game, Action::ChooseMode { mode: 1 });
    act(&mut game, Action::ChooseMode { mode: 0 });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Spell(opt),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(opt).zone, Zone::Graveyard);
    assert_eq!(
        game.state.players[opponent.index()].cards_drawn_this_turn,
        0
    );
}

#[test]
fn corruption_draws_once_when_accepted_and_whelp_sees_predeparture_faces() {
    let player = Player::P0;
    let mut game = scenario(player);
    let corruption = put(&mut game, player, "Corruption of Towashi", Zone::Hand);
    cast(&mut game, corruption, None);
    settle(&mut game);
    let first = named_token(&game, "@token/incubator")[0];
    assert_eq!(game.counter_count(first, CounterKind::PlusOne), 4);
    for _ in 0..2 {
        let awakening = put(&mut game, player, "Phyrexian Awakening", Zone::Hand);
        cast(&mut game, awakening, None);
        settle(&mut game);
    }
    let tokens = named_token(&game, "@token/incubator");
    for (token, accept) in [(tokens[0], false), (tokens[1], true)] {
        activate_first(&mut game, token);
        pass_pair(&mut game);
        pass_pair(&mut game);
        act(&mut game, Action::ChooseOptional { accept });
        settle(&mut game);
        assert_eq!(
            game.state.players[player.index()].cards_drawn_this_turn,
            u64::from(accept)
        );
    }
    activate_first(&mut game, tokens[2]);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);

    let whelp = put(&mut game, player, "Oculus Whelp", Zone::Battlefield);
    assert!(game.keywords(whelp).contains(Keywords::FLYING));
    let sweep = put(&mut game, player, "Day of Judgment", Zone::Hand);
    cast(&mut game, sweep, None);
    settle(&mut game);
    assert_eq!(game.object_view(whelp).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 2);
}

#[test]
fn conversion_mills_both_players_and_lookout_uses_the_live_graveyard() {
    let opponent = Player::P0;
    let player = opponent.other();
    let mut game = scenario(opponent);
    let lookout = put(&mut game, player, "Expedition Lookout", Zone::Battlefield);
    let creature = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let graveyard: Vec<_> = (0..6)
        .map(|_| put(&mut game, opponent, "Forest", Zone::Graveyard))
        .collect();
    assert!(game.keywords(lookout).contains(Keywords::DEFENDER));
    assert!(!game.keywords(lookout).contains(Keywords::CANT_BE_BLOCKED));

    act(&mut game, Action::Pass);
    let aura = put(&mut game, player, "Disturbing Conversion", Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(creature)));
    settle(&mut game);
    for owner in [player, opponent] {
        assert_eq!(game.state.players[owner.index()].library.len(), 6);
    }
    assert_eq!(stats(&game, creature), (-5, 3));
    assert!(game.keywords(lookout).contains(Keywords::CANT_BE_BLOCKED));

    game.state.active = player;
    game.state.priority = player;
    attacker_step(&mut game);
    assert!(
        game.legal_actions()
            .contains(&Action::Attack { card: lookout })
    );
    game.move_object(graveyard[0], Zone::Exile);
    reject(&mut game, Action::Attack { card: lookout });
    assert_eq!(stats(&game, creature), (-4, 3));
    assert!(!game.keywords(lookout).contains(Keywords::CANT_BE_BLOCKED));
}

#[test]
fn dispersal_prices_its_exact_target_and_surveils_after_the_bounce() {
    let opponent = Player::P0;
    let player = opponent.other();
    let mut game = scenario(opponent);
    let attacking = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let idle = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let spell = put(&mut game, player, "Ephara's Dispersal", Zone::Hand);
    let top = game.top_library_card(player).unwrap();
    game.state.players[player.index()].mana = [0, 1, 0, 0, 0, 0];

    attacker_step(&mut game);
    act(&mut game, Action::Attack { card: attacking });
    act(&mut game, Action::FinishAttackers);
    act(&mut game, Action::Pass);
    act(&mut game, Action::AnnounceCast { card: spell });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(idle),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(attacking),
        },
    );
    pay(&mut game);
    pass_pair(&mut game);
    assert_eq!(game.object_view(attacking).zone, Zone::Hand);
    let view = game.observe(player).library_choice.unwrap();
    assert!(view.surveil);
    assert_eq!(view.remaining.len(), 2);
    assert!(game.observe(opponent).library_choice.is_none());
    act(
        &mut game,
        Action::ArrangeLibrary {
            card: top,
            destination: LibraryDestination::Graveyard,
        },
    );
    choose(&mut game, |action| {
        matches!(
            action,
            Action::ArrangeLibrary {
                destination: LibraryDestination::Top,
                ..
            }
        )
    });
    settle(&mut game);
    assert_eq!(game.object_view(top).zone, Zone::Graveyard);
}

#[test]
fn faerie_mastermind_reads_the_opponents_draw_ordinal_from_before_it_entered() {
    let opponent = Player::P0;
    let player = opponent.other();
    let mut game = scenario(opponent);
    game.begin_step(Step::Upkeep);
    pass_pair(&mut game);
    game.state.players[player.index()].mana = [8; 6];
    assert_eq!(
        game.state.players[opponent.index()].cards_drawn_this_turn,
        1
    );
    act(&mut game, Action::Pass);
    let faerie = put(&mut game, player, "Faerie Mastermind", Zone::Hand);
    cast(&mut game, faerie, None);
    settle(&mut game);
    assert!(game.keywords(faerie).contains(Keywords::FLYING));

    act(&mut game, Action::Pass);
    activate_first(&mut game, faerie);
    settle(&mut game);
    assert_eq!(
        game.state.players[opponent.index()].cards_drawn_this_turn,
        2
    );
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 2);
    act(&mut game, Action::Pass);
    activate_first(&mut game, faerie);
    settle(&mut game);
    assert_eq!(
        game.state.players[opponent.index()].cards_drawn_this_turn,
        3
    );
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 3);
}

#[test]
fn skaab_returns_an_exact_older_battle_but_cannot_take_a_legendary_creature() {
    let player = Player::P0;
    let mut game = scenario(player);
    let battle = put(&mut game, player, "Invasion of Belenon", Zone::Graveyard);
    let invalid = put(
        &mut game,
        player,
        "Ajani, Caller of the Pride",
        Zone::Graveyard,
    );
    let foreign = put(&mut game, player.other(), "Opt", Zone::Library);
    let milled = put(&mut game, player, "Disenchant", Zone::Library);
    let skaab = put(&mut game, player, "Halo-Charged Skaab", Zone::Hand);
    cast(&mut game, skaab, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    assert_eq!(game.object_view(foreign).zone, Zone::Graveyard);
    assert_eq!(game.object_view(milled).zone, Zone::Graveyard);
    let choice = game.observe(player).milled_choice.unwrap();
    let object = game.object_ref(battle);
    assert!(choice.candidates.contains(&object));
    assert!(choice.candidates.contains(&game.object_ref(milled)));
    for id in [invalid, foreign] {
        let object = game.object_ref(id);
        reject(&mut game, Action::SelectMilled { object });
    }
    act(&mut game, Action::SelectMilled { object });
    settle(&mut game);
    assert_eq!(game.top_library_card(player), Some(battle));
}

#[test]
fn oracle_chooses_draw_discard_on_entry_and_shuffles_on_death() {
    let player = Player::P0;
    let mut game = scenario(player);
    let costly = put(&mut game, player, "Hill Giant", Zone::Graveyard);
    let cheap = put(&mut game, player, "Negate", Zone::Graveyard);
    let foreign = put(&mut game, player.other(), "Hill Giant", Zone::Graveyard);
    let oracle = put(&mut game, player, "Oracle of Tragedy", Zone::Hand);
    let discard = game.top_library_card(player).unwrap();
    cast(&mut game, oracle, None);
    pass_pair(&mut game);
    act(&mut game, Action::ChooseMode { mode: 0 });
    pass_pair(&mut game);
    act(&mut game, Action::Discard { card: discard });
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
    assert_eq!(game.object_view(discard).zone, Zone::Graveyard);

    game.move_object(oracle, Zone::Graveyard);
    game.prepare_triggers();
    act(&mut game, Action::ChooseMode { mode: 1 });
    for card in [cheap, foreign] {
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
    }
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(costly),
        },
    );
    act(&mut game, Action::FinishTargets);
    settle(&mut game);
    assert_eq!(game.object_view(costly).zone, Zone::Library);
    assert_eq!(game.object_view(cheap).zone, Zone::Graveyard);
}

#[test]
fn sunder_puts_incubation_after_targeted_destruction_or_before_an_untargeted_choice() {
    let player = Player::P0;
    let mut game = scenario(player);
    let opposing_artifact = put(&mut game, player.other(), "Candy Trail", Zone::Battlefield);
    let spell = put(&mut game, player, "Sunder the Gateway", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    act(&mut game, Action::ChooseMode { mode: 0 });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(opposing_artifact),
        },
    );
    pay(&mut game);
    let mut invalid = game.clone();
    invalid.move_object(opposing_artifact, Zone::Exile);
    settle(&mut invalid);
    assert!(named_token(&invalid, "@token/incubator").is_empty());

    settle(&mut game);
    assert_eq!(game.object_view(opposing_artifact).zone, Zone::Graveyard);
    let old = game.object_ref(named_token(&game, "@token/incubator")[0]);
    assert_eq!(game.counter_count(old.card, CounterKind::PlusOne), 2);

    let spell = put(&mut game, player, "Sunder the Gateway", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    act(&mut game, Action::ChooseMode { mode: 1 });
    pay(&mut game);
    pass_pair(&mut game);
    let new = game.object_ref(named_token(&game, "@token/incubator")[1]);
    assert_eq!(game.counter_count(new.card, CounterKind::PlusOne), 2);
    assert!(
        game.legal_actions()
            .contains(&Action::ChooseEffectObject { object: new })
    );
    reject(&mut game, Action::FinishEffectChoice);
    act(&mut game, Action::ChooseEffectObject { object: old });
    settle(&mut game);
    assert!(game.object_view(old.card).has_subtype("Phyrexian"));
    assert!(game.object_view(new.card).has_subtype("Incubator"));
}

#[test]
fn ravnica_excludes_two_color_targets_then_paragon_selects_exactly_two_colors() {
    let player = Player::P0;
    let mut game = scenario(player);
    let two = put(
        &mut game,
        player.other(),
        "Kraum, Violent Cacophony",
        Zone::Battlefield,
    );
    let eligible = put(&mut game, player.other(), "Candy Trail", Zone::Battlefield);
    let land = put(&mut game, player.other(), "Forest", Zone::Battlefield);
    let battle = cast_siege(&mut game, player, "Invasion of Ravnica", 4);
    for card in [two, land] {
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
    }
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(eligible),
        },
    );
    settle(&mut game);
    assert_eq!(game.object_view(eligible).zone, Zone::Exile);
    defeat_siege(&mut game, player, battle);
    assert_eq!(game.object_view(battle).name, "Guildpact Paragon");

    let chosen = put(&mut game, player, "Kraum, Violent Cacophony", Zone::Library);
    let wrong = put(&mut game, player, "Hill Giant", Zone::Library);
    let spell = put(&mut game, player, "Kraum, Violent Cacophony", Zone::Hand);
    cast(&mut game, spell, None);
    pass_pair(&mut game);
    assert_eq!(
        game.observe(player)
            .library_selection
            .unwrap()
            .remaining
            .len(),
        6
    );
    assert!(game.observe(player.other()).library_selection.is_none());
    reject(&mut game, Action::SelectLibrary { card: wrong });
    act(&mut game, Action::SelectLibrary { card: chosen });
    act(&mut game, Action::FinishLibrarySelection);
    settle(&mut game);
    assert_eq!(game.object_view(chosen).zone, Zone::Hand);
    assert!(
        game.observe(player.other())
            .known_hand
            .contains(&game.object_ref(chosen))
    );
    assert_eq!(game.object_view(wrong).zone, Zone::Library);
}

#[test]
fn gobakhans_private_exile_sets_a_surcharge_and_array_rewards_only_attackers() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let land = put(&mut game, opponent, "Forest", Zone::Hand);
    let card = put(&mut game, opponent, "Opt", Zone::Hand);
    let battle = cast_siege(&mut game, player, "Invasion of Gobakhan", 3);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(opponent),
        },
    );
    pass_pair(&mut game);
    assert!(game.observe(opponent).hand_choice.is_none());
    assert_eq!(
        game.observe(player)
            .hand_choice
            .unwrap()
            .inspected_cards
            .unwrap()
            .len(),
        2
    );
    let land = game.object_ref(land);
    reject(&mut game, Action::ChooseHandCard { object: Some(land) });
    let object = game.object_ref(card);
    act(
        &mut game,
        Action::ChooseHandCard {
            object: Some(object),
        },
    );
    settle(&mut game);
    assert_eq!(game.object_view(card).zone, Zone::Exile);

    let mut paid = game.clone();
    paid.state.players[opponent.index()].mana = [0, 1, 0, 0, 0, 0];
    act(&mut paid, Action::Pass);
    let taxed_cast = |action: &Action| {
        matches!(
            action, Action::AnnounceTaxedExile { object, .. } if object.card == card
        )
    };
    assert!(!paid.legal_actions().iter().any(taxed_cast));
    paid.state.players[opponent.index()].mana[5] = 2;
    choose(&mut paid, taxed_cast);
    assert_eq!(paid.observe(opponent).payment_request.unwrap().generic, 2);
    pay(&mut paid);
    assert_eq!(paid.object_view(card).zone, Zone::Stack);

    defeat_siege(&mut game, player, battle);
    assert_eq!(game.object_view(battle).name, "Lightshield Array");
    let attacker = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let bystander = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let opposing = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    attacker_step(&mut game);
    act(&mut game, Action::Attack { card: attacker });
    act(&mut game, Action::FinishAttackers);
    game.begin_step(Step::End);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.counter_count(attacker, CounterKind::PlusOne), 1);
    assert_eq!(game.counter_count(bystander, CounterKind::PlusOne), 0);
    activate_first(&mut game, battle);
    settle(&mut game);
    assert_eq!(game.object_view(battle).zone, Zone::Graveyard);
    let shield = Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE);
    assert!(game.keywords(attacker).contains(shield));
    assert!(game.keywords(bystander).contains(shield));
    assert!(!game.keywords(opposing).intersects(shield));
}

#[test]
fn theros_finds_auras_and_wingspan_convokes_into_epharas_third_enchantment() {
    use rustmage_core::engine::convoke::ConvokeContribution;
    let player = Player::P0;
    let mut game = scenario(player);
    let wingspan = put(&mut game, player, "Astral Wingspan", Zone::Library);
    let god = put(&mut game, player, "Heliod, the Radiant Dawn", Zone::Library);
    let unused = put(&mut game, player, "Phyrexian Awakening", Zone::Library);
    let battle = cast_siege(&mut game, player, "Invasion of Theros", 4);
    pass_pair(&mut game);
    assert!(
        game.legal_actions()
            .contains(&Action::ChooseSearch { card: god })
    );
    reject(&mut game, Action::ChooseSearch { card: unused });
    act(&mut game, Action::ChooseSearch { card: wingspan });
    act(&mut game, Action::FinishSearch);
    settle(&mut game);
    assert_eq!(game.object_view(wingspan).zone, Zone::Hand);
    defeat_siege(&mut game, player, battle);
    assert_eq!(game.object_view(battle).name, "Ephara, Ever-Sheltering");

    let old = put(&mut game, player, "Phyrexian Awakening", Zone::Battlefield);
    put(&mut game, player, "Seal from Existence", Zone::Battlefield);
    let creature = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    assert!(!game.keywords(battle).contains(Keywords::INDESTRUCTIBLE));

    act(&mut game, Action::AnnounceCast { card: wingspan });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(creature),
        },
    );
    act(&mut game, Action::BeginConvoke);
    let object = game.object_ref(creature);
    act(
        &mut game,
        Action::ChooseConvoker {
            object,
            contribution: ConvokeContribution::Generic,
        },
    );
    pay(&mut game);
    pass_pair(&mut game);
    order_own_triggers(&mut game);
    settle(&mut game);
    assert!(game.object_view(creature).tapped);
    assert_eq!(game.object_view(wingspan).attached_to, Some(object));
    assert_eq!(stats(&game, creature), (4, 4));
    assert!(game.keywords(creature).contains(Keywords::FLYING));
    assert!(
        game.keywords(battle)
            .contains(Keywords::LIFELINK.union(Keywords::INDESTRUCTIBLE))
    );
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 2);
    game.move_object(old, Zone::Graveyard);
    assert!(
        !game
            .keywords(battle)
            .intersects(Keywords::LIFELINK.union(Keywords::INDESTRUCTIBLE))
    );
}

#[test]
fn heliod_recovers_a_non_god_and_casts_off_turn_at_the_live_draw_discount() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = put(&mut game, player, "Heliod, the Radiant Dawn", Zone::Hand);
    let god = put(
        &mut game,
        player,
        "Heliod, the Radiant Dawn",
        Zone::Graveyard,
    );
    let enchantment = put(&mut game, player, "Phyrexian Awakening", Zone::Graveyard);
    cast(&mut game, source, None);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(god),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(enchantment),
        },
    );
    settle(&mut game);
    assert_eq!(game.object_view(enchantment).zone, Zone::Hand);

    act(
        &mut game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    if let Some(cost) = game
        .observe(player)
        .cost_choices
        .iter()
        .find(|choice| choice.activation_route == Some(ActivationCostRoute::Printed))
        .map(|choice| choice.index)
    {
        act(&mut game, Action::ChooseActivationCost { cost });
    }
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(source).name, "Heliod, the Warped Eclipse");

    game.state.active = opponent;
    game.state.priority = opponent;
    game.begin_step(Step::Upkeep);
    pass_pair(&mut game);
    assert_eq!(
        game.state.players[opponent.index()].cards_drawn_this_turn,
        1
    );
    game.state.players[player.index()].mana = [0, 0, 0, 0, 1, 0];
    act(&mut game, Action::Pass);
    let creature = put(&mut game, player, "Bear Cub", Zone::Hand);
    cast(&mut game, creature, None);
    settle(&mut game);
    assert_eq!(game.state.step, Step::Draw);
    assert_eq!(game.object_view(creature).zone, Zone::Battlefield);
    assert_eq!(game.state.players[player.index()].mana[4], 0);
}

#[test]
fn artistic_refusal_convokes_and_resolves_the_two_modes_in_order() {
    use rustmage_core::engine::convoke::ConvokeContribution;
    let opponent = Player::P0;
    let player = opponent.other();
    let mut game = scenario(opponent);
    let original = put(&mut game, opponent, "Bear Cub", Zone::Hand);
    let convoker = put(&mut game, player, "Omen Hawker", Zone::Battlefield);
    let spell = put(&mut game, player, "Artistic Refusal", Zone::Hand);
    let discard = game.top_library_card(player).unwrap();
    cast(&mut game, original, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::AnnounceCast { card: spell });
    act(&mut game, Action::ChooseMode { mode: 2 });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Spell(original),
        },
    );
    act(&mut game, Action::BeginConvoke);
    let object = game.object_ref(convoker);
    act(
        &mut game,
        Action::ChooseConvoker {
            object,
            contribution: ConvokeContribution::Blue,
        },
    );
    pay(&mut game);
    pass_pair(&mut game);
    assert_eq!(game.object_view(original).zone, Zone::Graveyard);
    assert!(game.object_view(convoker).tapped);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 2);
    act(&mut game, Action::Discard { card: discard });
    settle(&mut game);
    assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
}

#[test]
fn complete_the_circuit_allows_off_turn_sorcery_and_two_independent_retargets() {
    use rustmage_core::engine::convoke::ConvokeContribution;
    let opponent = Player::P0;
    let player = opponent.other();
    let mut game = scenario(opponent);
    let convoker = put(&mut game, player, "Omen Hawker", Zone::Battlefield);
    let circuit = put(&mut game, player, "Complete the Circuit", Zone::Hand);
    let spell = put(&mut game, player, "Scorching Shot", Zone::Hand);
    let targets = [(); 3].map(|_| put(&mut game, opponent, "Hill Giant", Zone::Battlefield));
    act(&mut game, Action::Pass);
    reject(&mut game, Action::AnnounceCast { card: spell });
    act(&mut game, Action::AnnounceCast { card: circuit });
    act(&mut game, Action::BeginConvoke);
    let object = game.object_ref(convoker);
    act(
        &mut game,
        Action::ChooseConvoker {
            object,
            contribution: ConvokeContribution::Blue,
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert!(game.object_view(convoker).tapped);
    act(&mut game, Action::Pass);
    cast(&mut game, spell, Some(Target::Card(targets[0])));
    pass_pair(&mut game);
    for target in &targets[1..] {
        act(
            &mut game,
            Action::SetStackTarget {
                index: 0,
                target: Target::Card(*target),
            },
        );
        act(&mut game, Action::FinishStackTargets);
    }
    assert_eq!(
        game.state.stack.iter().filter(|item| item.is_copy).count(),
        2
    );
    settle(&mut game);
    for target in targets {
        assert_eq!(game.object_view(target).zone, Zone::Graveyard);
    }
}

#[test]
fn arcavios_finds_an_owned_graveyard_spell_and_invocation_can_retarget_its_copy() {
    let player = Player::P0;
    let mut game = scenario(player);
    let spell = put(&mut game, player, "Lightning Strike", Zone::Graveyard);
    let foreign = put(
        &mut game,
        player.other(),
        "Lightning Strike",
        Zone::Graveyard,
    );
    let siege = cast_siege(&mut game, player, "Invasion of Arcavios", 7);
    pass_pair(&mut game);
    let rng = game.state.rng;
    act(
        &mut game,
        Action::OpenCombinedSearchSource {
            source: CombinedSearchSource::Graveyard,
        },
    );
    reject(&mut game, Action::ChooseSearch { card: foreign });
    act(&mut game, Action::ChooseSearch { card: spell });
    act(&mut game, Action::FinishSearch);
    settle(&mut game);
    assert_eq!(game.state.rng, rng);
    assert_eq!(game.object_view(spell).zone, Zone::Hand);
    assert!(
        game.observe(player.other())
            .known_hand
            .contains(&game.object_ref(spell))
    );

    defeat_siege(&mut game, player, siege);
    assert_eq!(game.object_view(siege).name, "Invocation of the Founders");
    let victim = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    cast(&mut game, spell, Some(Target::Card(victim)));
    pass_pair(&mut game);
    act(&mut game, Action::ChooseOptional { accept: true });
    act(
        &mut game,
        Action::SetStackTarget {
            index: 0,
            target: Target::Player(player.other()),
        },
    );
    act(&mut game, Action::FinishStackTargets);
    settle(&mut game);
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.other().index()].life, 17);
}

fn next_saga_chapter(game: &mut Game) {
    game.state.step = Step::Draw;
    pass_pair(game);
}

#[test]
fn elesh_damage_tax_and_argent_chapters_preserve_only_the_listed_permanents() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let elesh = put(&mut game, player, "Elesh Norn", Zone::Battlefield);
    assert!(game.keywords(elesh).contains(Keywords::VIGILANCE));
    let costs = [(); 3].map(|_| put(&mut game, player, "Bear Cub", Zone::Battlefield));
    let ordinary = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let phyrexian = put(
        &mut game,
        opponent,
        "Alabaster Host Sanctifier",
        Zone::Battlefield,
    );
    let artifact = put(&mut game, opponent, "Short Bow", Zone::Battlefield);
    let land = put(&mut game, opponent, "Forest", Zone::Battlefield);
    let ignored = put(
        &mut game,
        opponent,
        "Phyrexian Awakening",
        Zone::Battlefield,
    );

    let mut damage = game.clone();
    act(&mut damage, Action::Pass);
    let shock = put(&mut damage, opponent, "Shock", Zone::Hand);
    cast(&mut damage, shock, Some(Target::Player(player)));
    pass_pair(&mut damage);
    pass_pair(&mut damage);
    let mut kept = damage.clone();
    choose(&mut kept, |action| {
        matches!(action, Action::PayResolutionMana { .. })
    });
    settle(&mut kept);
    assert_eq!(kept.state.players[opponent.index()].life, 20);
    act(&mut damage, Action::DeclineResolutionMana);
    settle(&mut damage);
    assert_eq!(damage.state.players[opponent.index()].life, 18);

    let original = game.object_ref(elesh);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: elesh,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    reject(&mut game, Action::ChooseAdditionalCost { object: original });
    for card in costs {
        let object = game.object_ref(card);
        act(&mut game, Action::ChooseAdditionalCost { object });
    }
    pay(&mut game);
    for card in costs {
        assert_eq!(game.object_view(card).zone, Zone::Graveyard);
    }
    pass_pair(&mut game);
    assert_eq!(game.object_view(elesh).name, "The Argent Etchings");
    assert_ne!(game.object_ref(elesh), original);
    pass_pair(&mut game);
    while matches!(game.state.pending, Pending::EffectChoice { .. }) {
        choose(&mut game, |action| {
            matches!(action, Action::ChooseEffectObject { .. })
        });
    }
    settle(&mut game);
    let tokens = named_token(&game, "@token/incubator-phyrexian");
    assert_eq!(tokens.len(), 5);
    for &token in &tokens {
        assert_eq!(game.counter_count(token, CounterKind::PlusOne), 2);
    }

    next_saga_chapter(&mut game);
    settle(&mut game);
    for &token in &tokens {
        assert_eq!(stats(&game, token), (3, 3));
        assert!(game.keywords(token).contains(Keywords::DOUBLE_STRIKE));
    }
    next_saga_chapter(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(elesh).name, "Elesh Norn");
    assert_eq!(game.object_view(ordinary).zone, Zone::Graveyard);
    assert_eq!(game.object_view(ignored).zone, Zone::Graveyard);
    for card in tokens.into_iter().chain([phyrexian, artifact, land]) {
        assert_eq!(game.object_view(card).zone, Zone::Battlefield);
    }
}

#[test]
fn jin_guards_the_transform_and_saga_resolves_draw_bounce_and_free_cast() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let jin = put(&mut game, player, "Jin-Gitaxias", Zone::Battlefield);
    for _ in 0..15 {
        put(&mut game, player, "Forest", Zone::Library);
    }
    for _ in 0..5 {
        put(&mut game, player, "Forest", Zone::Hand);
    }
    let free_spell = put(&mut game, player, "Knight of the New Coalition", Zone::Hand);
    let activation = Action::AnnounceActivate {
        card: jin,
        ability: 0,
        counter_payment: Counters::default(),
    };
    reject(&mut game, activation.clone());

    let mut ward = game.clone();
    act(&mut ward, Action::Pass);
    let removal = put(&mut ward, opponent, "Murder", Zone::Hand);
    cast(&mut ward, removal, Some(Target::Card(jin)));
    pass_pair(&mut ward);
    assert_eq!(ward.actor(), Some(opponent));
    assert_eq!(
        ward.observe(opponent)
            .resolution_payment
            .unwrap()
            .cost
            .generic,
        2
    );
    act(&mut ward, Action::DeclineResolutionMana);
    settle(&mut ward);
    assert_eq!(ward.object_view(jin).zone, Zone::Battlefield);

    let draw = put(&mut game, player, "Divination", Zone::Hand);
    cast(&mut game, draw, None);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 3);
    let human = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let phyrexian = put(
        &mut game,
        opponent,
        "Alabaster Host Sanctifier",
        Zone::Battlefield,
    );

    act(&mut game, activation);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(jin).name, "The Great Synthesis");
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 12);
    assert_eq!(game.maximum_hand_size(player), None);
    next_saga_chapter(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(human).zone, Zone::Hand);
    assert_eq!(game.object_view(phyrexian).zone, Zone::Battlefield);

    next_saga_chapter(&mut game);
    pass_pair(&mut game);
    assert!(game.observe(opponent).resolution_free_casts.is_none());
    let object = game.object_ref(free_spell);
    act(
        &mut game,
        Action::CastFreeDuringResolution {
            object,
            face: CastFace::Normal,
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    act(&mut game, Action::FinishResolutionCasts);
    settle(&mut game);
    assert_eq!(game.object_view(jin).name, "Jin-Gitaxias");
    assert_eq!(game.maximum_hand_size(player), Some(7));
    assert_eq!(game.object_view(free_spell).zone, Zone::Battlefield);
}
fn pay_loyalty(game: &mut Game, card: CardId, ability: u16, target: Option<CardId>) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
    if let Some(target) = target {
        act(
            game,
            Action::ChooseTarget {
                target: Target::Card(target),
            },
        );
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
    settle(game);
}

#[test]
fn archangel_elspeth_uses_all_three_loyalty_abilities() {
    let player = Player::P0;
    let mut game = scenario(player);
    let elspeth = put(&mut game, player, "Archangel Elspeth", Zone::Hand);
    let bear = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let cheap = put(&mut game, player, "Hearthborn Battler", Zone::Graveyard);
    let gear = put(&mut game, player, "Short Bow", Zone::Graveyard);
    let land = put(&mut game, player, "Forest", Zone::Graveyard);
    let costly = put(&mut game, player, "Hill Giant", Zone::Graveyard);
    let foreign = put(&mut game, player.other(), "Bear Cub", Zone::Graveyard);
    cast(&mut game, elspeth, None);
    settle(&mut game);
    assert_eq!(game.counter_count(elspeth, CounterKind::Loyalty), 4);

    let mut create = game.clone();
    pay_loyalty(&mut create, elspeth, 0, None);
    assert_eq!(create.counter_count(elspeth, CounterKind::Loyalty), 5);
    let token = named_token(&create, "@token/mom-soldier-lifelink")[0];
    assert_eq!(stats(&create, token), (1, 1));
    assert!(create.object_view(token).has_subtype("Soldier"));
    assert!(create.keywords(token).contains(Keywords::LIFELINK));

    let mut upgrade = game.clone();
    pay_loyalty(&mut upgrade, elspeth, 1, Some(bear));
    assert_eq!(upgrade.counter_count(elspeth, CounterKind::Loyalty), 2);
    assert_eq!(upgrade.counter_count(bear, CounterKind::PlusOne), 2);
    assert!(upgrade.object_view(bear).has_subtype("Bear"));
    assert!(upgrade.object_view(bear).has_subtype("Angel"));
    assert!(upgrade.keywords(bear).contains(Keywords::FLYING));
    upgrade.state.step = Step::End;
    pass_pair(&mut upgrade);
    assert!(upgrade.keywords(bear).contains(Keywords::FLYING));

    reject(
        &mut game,
        Action::AnnounceActivate {
            card: elspeth,
            ability: 2,
            counter_payment: Counters::default(),
        },
    );
    game.add_counter(elspeth, CounterKind::Loyalty, 2);
    pay_loyalty(&mut game, elspeth, 2, None);
    assert_eq!(game.object_view(elspeth).zone, Zone::Graveyard);
    for card in [cheap, gear] {
        assert_eq!(game.object_view(card).zone, Zone::Battlefield);
    }
    for card in [land, costly, foreign] {
        assert_eq!(game.object_view(card).zone, Zone::Graveyard);
    }
}
