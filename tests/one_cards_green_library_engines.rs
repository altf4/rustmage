use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn activate(game: &mut Game, card: CardId, ability: u16, target: Option<Target>) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
    if let Some(target) = target {
        act(game, Action::ChooseTarget { target });
    }
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn cast_x(game: &mut Game, source: CardId, x: u32) {
    act(game, Action::AnnounceCast { card: source });
    act(game, Action::ChooseX { value: x });
    pay(game);
    passes(game);
}

#[test]
fn one_green_library_engines_conduit_play_lands_and_prohibits_only_after_successful_cast() {
    let p = Player::P1;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Conduit of Worlds", Zone::Battlefield);
    let land = put(&mut game, p, "Forest", Zone::Graveyard);
    let creature = put(&mut game, p, "Grizzly Bears", Zone::Graveyard);
    let other = put(&mut game, p.other(), "Grizzly Bears", Zone::Graveyard);
    let first_spell = put(&mut game, p, "Shock", Zone::Hand);
    let base = game.clone();
    let play = Action::PlayLand { card: land };
    assert!(game.legal_actions().contains(&play));

    act(
        &mut game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    for invalid in [land, other] {
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(invalid),
            },
        );
    }
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(creature),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    passes(&mut game);
    let mut decline = game.clone();
    act(&mut decline, Action::FinishResolutionCasts);
    assert!(!decline.observe(p).casting_prohibited);
    assert_eq!(decline.object_view(creature).zone, Zone::Graveyard);

    let object = game.object_ref(creature);
    act(
        &mut game,
        Action::CastExiledDuringResolution {
            object,
            face: CastFace::Normal,
        },
    );
    pay(&mut game);
    if matches!(game.state.pending, Pending::ResolutionCasts { .. }) {
        act(&mut game, Action::FinishResolutionCasts);
    }
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Battlefield);
    assert!(game.observe(p).casting_prohibited);
    assert!(!game.observe(p.other()).casting_prohibited);
    reject(&mut game, Action::AnnounceCast { card: first_spell });
    act(&mut game, play);
    assert_eq!(game.object_view(land).zone, Zone::Battlefield);

    game = base;
    cast(&mut game, first_spell, Some(Target::Player(p.other())));
    settle(&mut game);
    activate(&mut game, source, 0, Some(Target::Card(creature)));
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Graveyard);
    assert!(game.object_view(source).tapped);
}

#[test]
fn one_green_library_engines_expand_checks_private_selection_and_actual_entries() {
    let p = Player::P1;
    for count in 0..=2 {
        let mut game = scenario(p);
        let target = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
        game.add_counter(target, CounterKind::Oil, 1);
        let land = ["Forest", "Island"].map(|name| put(&mut game, p, name, Zone::Library));
        let instant = put(&mut game, p, "Shock", Zone::Library);
        let source = put(&mut game, p, "Expand the Sphere", Zone::Hand);
        cast(&mut game, source, None);
        passes(&mut game);
        assert_eq!(
            game.observe(p).library_selection.unwrap().remaining.len(),
            6
        );
        assert!(game.observe(p.other()).library_selection.is_none());
        reject(&mut game, Action::SelectLibrary { card: instant });
        for &card in &land[..count] {
            act(&mut game, Action::SelectLibrary { card });
        }
        act(&mut game, Action::FinishLibrarySelection);
        for &card in &land[..count] {
            assert_eq!(game.object_view(card).zone, Zone::Battlefield);
            assert!(game.object_view(card).tapped);
        }
        for _ in count..2 {
            let object = game.object_ref(target);
            act(&mut game, Action::ProliferatePermanent { object });
            act(&mut game, Action::FinishProliferate);
        }
        assert!(game.observe(p).proliferate_choice.is_none());
        assert_eq!(
            game.counter_count(target, CounterKind::Oil),
            3 - count as u64
        );
    }
}

#[test]
fn one_green_library_engines_twilight_reveals_x_plus_one_and_moves_one_group() {
    let p = Player::P0;
    for (x, to_battlefield) in [(0, false), (4, false), (5, false), (5, true)] {
        let mut game = scenario(p);
        let source = put(&mut game, p, "Green Sun's Twilight", Zone::Hand);
        let cards = [
            "Plains",
            "Shock",
            "Opt",
            "Aegis Turtle",
            "Grizzly Bears",
            "Forest",
        ]
        .map(|name| put(&mut game, p, name, Zone::Library));
        cast_x(&mut game, source, x);
        assert_eq!(
            game.observe(p.other())
                .library_selection
                .unwrap()
                .remaining
                .len(),
            x as usize + 1
        );
        act(&mut game, Action::SelectLibrary { card: cards[5] });
        if x > 0 {
            act(&mut game, Action::SelectLibrary { card: cards[4] });
            reject(&mut game, Action::SelectLibrary { card: cards[3] });
        }
        act(&mut game, Action::FinishLibrarySelection);
        if x >= 5 {
            act(
                &mut game,
                Action::ChooseOptional {
                    accept: to_battlefield,
                },
            );
        }
        settle(&mut game);
        let zone = if to_battlefield {
            Zone::Battlefield
        } else {
            Zone::Hand
        };
        assert_eq!(game.object_view(cards[5]).zone, zone);
        assert_eq!(
            game.object_view(cards[4]).zone,
            if x > 0 { zone } else { Zone::Library }
        );
    }
}

fn choose_cast_cost(game: &mut Game, clause: CastCostClause) {
    let actor = game.actor().unwrap();
    let clause = game
        .observe(actor)
        .cast_costs
        .unwrap()
        .clauses
        .iter()
        .position(|row| row.clause == clause && !row.paid)
        .unwrap() as u16;
    act(game, Action::ChooseCastCost { clause });
}

#[test]
fn one_green_library_engines_nissa_compleated_and_horror_samples_live_or_last_loyalty() {
    let p = Player::P1;
    for life in [0, 2, 4] {
        let mut game = scenario(p);
        let source = put(&mut game, p, "Nissa, Ascended Animist", Zone::Hand);
        let bear = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
        let artifact = put(&mut game, p.other(), "Candy Trail", Zone::Battlefield);
        let _ = put(&mut game, p, "Forest", Zone::Battlefield);
        let _ = put(&mut game, p, "Commercial District", Zone::Battlefield);
        let _ = put(&mut game, p.other(), "Forest", Zone::Battlefield);
        act(&mut game, Action::AnnounceCast { card: source });
        let route = game
            .observe(p)
            .cost_choices
            .into_iter()
            .find(|choice| choice.phyrexian_life.unwrap_or(0) == life)
            .unwrap();
        act(&mut game, Action::ChooseSpellCost { cost: route.index });
        if life > 0 {
            act(&mut game, Action::BeginOrderedCosts);
            choose_cast_cost(&mut game, CastCostClause::Life(life));
            choose_cast_cost(&mut game, CastCostClause::Mana);
        }
        act(
            &mut game,
            Action::PayCosts {
                payment: [0, 0, 0, 0, 4 - u32::from(life / 2), 3],
            },
        );
        settle(&mut game);
        assert_eq!(game.state.players[p.index()].life, 20 - i128::from(life));
        assert_eq!(
            game.counter_count(source, CounterKind::Loyalty),
            7 - u64::from(life)
        );

        if life == 0 {
            let mut ultimate = game.clone();
            activate(&mut ultimate, source, 2, None);
            settle(&mut ultimate);
            assert_eq!(ultimate.object_view(source).zone, Zone::Graveyard);
            assert_eq!(stats(&ultimate, bear), (4, 4));
            assert!(
                ultimate
                    .object_view(bear)
                    .keywords
                    .contains(Keywords::TRAMPLE)
            );
            let later = put(&mut ultimate, p, "Grizzly Bears", Zone::Battlefield);
            assert_eq!(stats(&ultimate, later), (2, 2));

            let mut destroy = game.clone();
            activate(&mut destroy, source, 1, Some(Target::Card(artifact)));
            settle(&mut destroy);
            assert_eq!(destroy.object_view(artifact).zone, Zone::Graveyard);
            assert_eq!(destroy.counter_count(source, CounterKind::Loyalty), 6);
        }

        activate(&mut game, source, 0, None);
        game.add_counter(source, CounterKind::Loyalty, 1);
        if life == 4 {
            game.move_object(source, Zone::Exile);
        }
        settle(&mut game);
        let token = game
            .observe(p)
            .objects
            .into_iter()
            .find(|o| o.is_token())
            .unwrap();
        let size = 9 - i128::from(life);
        assert_eq!(
            (token.power, token.toughness, token.colors),
            (size, size, 16)
        );
        assert!(token.has_subtype("Horror") && token.has_subtype("Phyrexian"));
    }
}

#[test]
fn one_green_library_engines_zopandrel_doubles_and_pays_two_other_creatures() {
    let p = Player::P0;
    let mut game = scenario(p.other());
    let source = put(&mut game, p, "Zopandrel, Hunger Dominus", Zone::Battlefield);
    let first = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut game, p, "Aegis Turtle", Zone::Battlefield);
    let opposing = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    assert!(game.object_view(source).keywords.contains(Keywords::REACH));
    game.begin_step(Step::BeginCombat);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(stats(&game, source), (8, 12));
    assert_eq!(stats(&game, first), (4, 4));
    assert_eq!(stats(&game, second), (0, 10));
    assert_eq!(stats(&game, opposing), (2, 2));

    if game.actor() != Some(p) {
        act(&mut game, Action::Pass);
    }
    act(
        &mut game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    let choices = game.observe(p).cost_choices;
    assert_eq!(choices.len(), 3);
    let route = choices
        .iter()
        .find(|choice| {
            choice.activation_route == Some(ActivationCostRoute::PhyrexianMultipleLife(4))
        })
        .unwrap();
    act(
        &mut game,
        Action::ChooseActivationCost { cost: route.index },
    );
    for invalid in [source, opposing] {
        let object = game.object_ref(invalid);
        reject(&mut game, Action::ChooseAdditionalCost { object });
    }
    for victim in [first, second] {
        let object = game.object_ref(victim);
        act(&mut game, Action::ChooseAdditionalCost { object });
    }
    act(&mut game, Action::PayCosts { payment: [0; 6] });
    assert_eq!(game.state.players[p.index()].life, 16);
    for victim in [first, second] {
        assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
    }
    settle(&mut game);
    assert_eq!(game.counter_count(source, CounterKind::Indestructible), 1);
    assert!(
        game.object_view(source)
            .keywords
            .contains(Keywords::INDESTRUCTIBLE)
    );
}
