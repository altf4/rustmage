use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn target_card(game: &mut Game, card: CardId) {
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

fn token(game: &Game, card: Card) -> CardId {
    game.observe(Player::P0)
        .objects
        .into_iter()
        .find(|view| view.is_token() && view.zone == Zone::Battlefield && view.card == card)
        .unwrap()
        .id
}

fn attack(game: &mut Game, ids: &[CardId]) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    for &card in ids {
        game.state.objects[card as usize].summoning_sick = false;
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
}

#[test]
fn annex_sentry_and_ossification_link_their_exact_eligible_targets() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let plains = put(&mut game, player, "Plains", Zone::Battlefield);
    let nonbasic = put(&mut game, player, "Sacred Foundry", Zone::Battlefield);
    let cheap = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    let expensive = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let own = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let sentry = put(&mut game, player, "Annex Sentry", Zone::Hand);
    cast(&mut game, sentry, None);
    pass_pair(&mut game);
    for card in [expensive, own] {
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
    }
    target_card(&mut game, cheap);
    settle(&mut game);
    assert_eq!(game.object_view(cheap).zone, Zone::Exile);
    assert_eq!(game.object_view(sentry).toxic, 1);
    game.move_object(sentry, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.object_view(cheap).zone, Zone::Battlefield);

    let aura = put(&mut game, player, "Ossification", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: aura });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(nonbasic),
        },
    );
    target_card(&mut game, plains);
    pay(&mut game);
    pass_pair(&mut game);
    target_card(&mut game, expensive);
    settle(&mut game);
    assert_eq!(game.object_view(expensive).zone, Zone::Exile);
    game.move_object(plains, Zone::Graveyard);
    pass_pair(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(aura).zone, Zone::Graveyard);
    assert_eq!(game.object_view(expensive).zone, Zone::Battlefield);
}

#[test]
fn hive_raptor_and_chorus_interact_through_effective_toxic() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let hive = put(&mut game, player, "Skrelv's Hive", Zone::Hand);
    let chorus = put(&mut game, player, "Crawling Chorus", Zone::Hand);
    let bear = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    for spell in [hive, chorus] {
        cast(&mut game, spell, None);
        settle(&mut game);
    }
    assert!(!game.keywords(chorus).contains(Keywords::LIFELINK));
    game.state.players[opponent.index()].poison_counters = 3;
    assert!(game.keywords(chorus).contains(Keywords::LIFELINK));
    assert!(!game.keywords(bear).contains(Keywords::LIFELINK));

    let raptor = put(&mut game, player, "Flensing Raptor", Zone::Hand);
    cast(&mut game, raptor, None);
    pass_pair(&mut game);
    for card in [raptor, bear] {
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
    }
    target_card(&mut game, chorus);
    settle(&mut game);
    assert_eq!(stats(&game, chorus), (2, 2));
    assert!(game.keywords(chorus).contains(Keywords::FLYING));
    assert_eq!(game.object_view(raptor).toxic, 1);

    game.move_object(chorus, Zone::Graveyard);
    game.prepare_triggers();
    settle(&mut game);
    let first = token(&game, Card::from_catalogue_id(6677));
    assert_eq!(game.object_view(first).toxic, 1);
    assert!(game.keywords(first).contains(Keywords::CANT_BLOCK));

    let life = game.state.players[player.index()].life;
    game.begin_step(Step::Upkeep);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, life - 1);
    assert_eq!(
        game.observe(player)
            .objects
            .iter()
            .filter(|object| {
                object.is_token()
                    && object.card == Card::from_catalogue_id(6677)
                    && object.zone == Zone::Battlefield
            })
            .count(),
        2
    );
}

#[test]
fn white_deck_creatures_supply_strike_corrupted_growth_and_equipping() {
    let player = Player::P0;
    let mut game = scenario(player);
    let duel = put(&mut game, player, "Duelist of Deep Faith", Zone::Hand);
    let jaw = put(&mut game, player, "Jawbone Duelist", Zone::Hand);
    let glider = put(&mut game, player, "Incisor Glider", Zone::Hand);
    let helm = put(&mut game, player, "Goldwarden's Helm", Zone::Hand);
    for card in [duel, jaw, glider, helm] {
        cast(&mut game, card, None);
        settle(&mut game);
    }
    assert_eq!(game.object_view(duel).toxic, 1);
    assert_eq!(game.object_view(jaw).toxic, 1);
    assert!(game.keywords(duel).contains(Keywords::FIRST_STRIKE));
    assert!(game.keywords(jaw).contains(Keywords::DOUBLE_STRIKE));
    let mut enemy_turn = game.clone();
    enemy_turn.state.active = player.other();
    assert!(!enemy_turn.keywords(duel).contains(Keywords::FIRST_STRIKE));

    let rebel = token(&game, Card::from_catalogue_id(6678));
    assert_eq!(stats(&game, rebel), (2, 3));
    act(
        &mut game,
        Action::AnnounceActivate {
            card: helm,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    target_card(&mut game, jaw);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, rebel), (2, 2));
    assert_eq!(stats(&game, jaw), (1, 2));

    game.state.players[player.other().index()].poison_counters = 3;
    let mut below = game.clone();
    below.state.players[player.other().index()].poison_counters = 2;
    attack(&mut below, &[glider]);
    settle(&mut below);
    assert_eq!(stats(&below, jaw), (1, 2));
    attack(&mut game, &[glider]);
    settle(&mut game);
    assert_eq!(stats(&game, jaw), (2, 3));
    assert_eq!(stats(&game, glider), (2, 4));
}

#[test]
fn blue_deck_oil_prologue_and_corrupted_cost_are_live() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let seer = put(&mut game, player, "Glistener Seer", Zone::Hand);
    let ichor = put(&mut game, player, "Ichor Synthesizer", Zone::Hand);
    let prologue = put(&mut game, player, "Prologue to Phyresis", Zone::Hand);
    for card in [seer, ichor] {
        cast(&mut game, card, None);
        settle(&mut game);
    }
    assert_eq!(game.counter_count(seer, CounterKind::Oil), 3);
    game.state.objects[seer as usize].summoning_sick = false;
    act(
        &mut game,
        Action::AnnounceActivate {
            card: seer,
            ability: 0,
            counter_payment: Counters::of(CounterKind::Oil, 1),
        },
    );
    if game
        .legal_actions()
        .iter()
        .any(|a| matches!(a, Action::PayCosts { .. }))
    {
        pay(&mut game);
    }
    pass_pair(&mut game);
    choose(&mut game, |action| {
        matches!(
            action,
            Action::ArrangeLibrary {
                destination: LibraryDestination::Top,
                ..
            }
        )
    });
    assert_eq!(game.counter_count(seer, CounterKind::Oil), 2);
    assert!(game.object_view(seer).tapped);

    game.state.players[opponent.index()].poison_counters = 2;
    game.add_counter(ichor, CounterKind::Oil, 3);
    assert_eq!(stats(&game, ichor), (1, 3));
    let discount = put(&mut game, player, "Distorted Curiosity", Zone::Hand);
    let mut below = game.clone();
    below.state.players[player.index()].mana = [0, 1, 0, 0, 0, 0];
    reject(&mut below, Action::AnnounceCast { card: discount });

    cast(&mut game, prologue, None);
    settle(&mut game);
    assert_eq!(game.state.players[opponent.index()].poison_counters, 3);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
    assert_eq!(game.counter_count(ichor, CounterKind::Oil), 4);
    assert_eq!(stats(&game, ichor), (3, 3));
    assert!(game.keywords(ichor).contains(Keywords::CANT_BE_BLOCKED));
    game.state.players[player.index()].mana = [0, 1, 0, 0, 0, 0];
    cast(&mut game, discount, None);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 3);
}

#[test]
fn augury_dose_and_snare_proliferate_after_their_other_effects() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    game.state.players[opponent.index()].poison_counters = 1;
    let draw = put(&mut game, player, "Island", Zone::Library);
    let augury = put(&mut game, player, "Experimental Augury", Zone::Hand);
    cast(&mut game, augury, None);
    pass_pair(&mut game);
    assert!(game.observe(opponent).library_selection.is_none());
    act(&mut game, Action::SelectLibrary { card: draw });
    act(&mut game, Action::FinishLibrarySelection);
    while matches!(game.state.pending, Pending::EffectLibrarySelection { .. }) {
        choose(&mut game, |action| {
            matches!(
                action,
                Action::OrderLibraryBottom { .. } | Action::FinishLibrarySelection
            )
        });
    }
    assert_eq!(game.object_view(draw).zone, Zone::Hand);
    act(&mut game, Action::ProliferatePlayer { player: opponent });
    act(&mut game, Action::FinishProliferate);

    let bear = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    let giant = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let dose = put(&mut game, player, "Mesmerizing Dose", Zone::Hand);
    cast(&mut game, dose, Some(Target::Card(bear)));
    pass_pair(&mut game);
    pass_pair(&mut game);
    assert!(game.object_view(bear).tapped);
    act(&mut game, Action::FinishProliferate);
    game.untap_objects(&[bear], untap_rules::UntapCause::ControllerStep(opponent));
    assert!(game.object_view(bear).tapped);
    game.untap_objects(&[bear], untap_rules::UntapCause::Effect);
    assert!(!game.object_view(bear).tapped);

    let snare = put(&mut game, player, "Serum Snare", Zone::Hand);
    let mut large = game.clone();
    cast(&mut large, snare, Some(Target::Card(giant)));
    settle(&mut large);
    assert_eq!(large.object_view(giant).zone, Zone::Hand);
    cast(&mut game, snare, Some(Target::Card(bear)));
    pass_pair(&mut game);
    assert_eq!(game.object_view(bear).zone, Zone::Hand);
    act(&mut game, Action::ProliferatePlayer { player: opponent });
    act(&mut game, Action::FinishProliferate);
    assert_eq!(game.state.players[opponent.index()].poison_counters, 3);
}

#[test]
fn thrummingbird_proliferates_from_a_player_combat_hit() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let bird = put(&mut game, player, "Thrummingbird", Zone::Hand);
    cast(&mut game, bird, None);
    settle(&mut game);
    game.state.players[opponent.index()].poison_counters = 1;
    attack(&mut game, &[bird]);
    pass_pair(&mut game);
    act(&mut game, Action::FinishBlockers);
    pass_pair(&mut game);
    pass_pair(&mut game);
    act(&mut game, Action::ProliferatePlayer { player: opponent });
    act(&mut game, Action::FinishProliferate);
    assert_eq!(game.state.players[opponent.index()].poison_counters, 2);
}

#[test]
fn jace_compleated_uses_real_payment_and_preserves_variable_loyalty() {
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Jace, the Perfected Mind", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: source });
    let costs = game.observe(player).cost_choices;
    let mut paid_life = game.clone();
    let cost = costs
        .iter()
        .find(|option| option.phyrexian_life == Some(2))
        .unwrap()
        .index;
    act(&mut paid_life, Action::ChooseSpellCost { cost });
    act(&mut paid_life, Action::BeginOrderedCosts);
    for cost in [CastCostClause::Life(2), CastCostClause::Mana] {
        let clause = paid_life
            .state
            .announcing
            .as_ref()
            .unwrap()
            .cast_costs
            .as_ref()
            .unwrap()
            .clauses
            .iter()
            .position(|row| row.clause == cost && !row.paid)
            .unwrap() as u16;
        act(&mut paid_life, Action::ChooseCastCost { clause });
    }
    pay(&mut paid_life);
    settle(&mut paid_life);
    assert_eq!(paid_life.counter_count(source, CounterKind::Loyalty), 3);

    let cost = costs
        .iter()
        .find(|option| option.phyrexian_life.unwrap_or(0) == 0)
        .unwrap()
        .index;
    act(&mut game, Action::ChooseSpellCost { cost });
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(source, CounterKind::Loyalty), 5);

    let mut reduce_power = game.clone();
    let giant = put(
        &mut reduce_power,
        player.other(),
        "Hill Giant",
        Zone::Battlefield,
    );
    act(
        &mut reduce_power,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    target_card(&mut reduce_power, giant);
    pay(&mut reduce_power);
    settle(&mut reduce_power);
    assert_eq!(stats(&reduce_power, giant), (0, 3));

    let mut draw_three = game.clone();
    for _ in 0..17 {
        put(&mut draw_three, player.other(), "Forest", Zone::Graveyard);
    }
    act(
        &mut draw_three,
        Action::AnnounceActivate {
            card: source,
            ability: 1,
            counter_payment: Counters::default(),
        },
    );
    act(
        &mut draw_three,
        Action::ChooseTarget {
            target: Target::Player(player.other()),
        },
    );
    if draw_three.legal_actions().contains(&Action::FinishTargets) {
        act(&mut draw_three, Action::FinishTargets);
    }
    pay(&mut draw_three);
    settle(&mut draw_three);
    assert_eq!(
        draw_three.state.players[player.index()].cards_drawn_this_turn,
        3
    );

    act(
        &mut game,
        Action::AnnounceActivate {
            card: source,
            ability: 2,
            counter_payment: Counters::default(),
        },
    );
    act(&mut game, Action::ChooseSourceCounterAmount { amount: 2 });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(player.other()),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(source, CounterKind::Loyalty), 3);
    assert_eq!(game.state.players[player.other().index()].library.len(), 2);
}
