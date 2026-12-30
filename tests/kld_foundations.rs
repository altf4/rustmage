//! Played engine-audit fixtures for exact mana payment and entry continuations.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const SERVO: Card = Card::from_catalogue_id(5487);
const ENERGY: PlayerCounterKind = PlayerCounterKind::Energy;

const FABRICATING_CREATURE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::may(2),
        Instruction::PutCounters {
            subject: Subject::Source,
            kind: CounterKind::PlusOne,
            amount: AmountValue::Fixed(2),
        },
        Instruction::Skip(1),
        Instruction::create_tokens(SERVO, 2),
    ])],
    ..CardRules::EMPTY
};

const ENERGY_LAND: CardRules = CardRules {
    effect: Effect::Land,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::PutPlayerCountersScaled {
            players: PlayerSet::Controller,
            kind: ENERGY,
            amount: AmountValue::Fixed(1),
        },
    ])],
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::tap(&[
            Instruction::ActivationPlayerCounterCost(PlayerCounterCost {
                kind: ENERGY,
                amount: 1,
            }),
            Instruction::AddMana(ManaProduction::any_color(1)),
        ]),
    ],
    ..CardRules::EMPTY
};

fn pass_twice(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn servo_count(game: &Game, controller: Player) -> usize {
    game.observe(controller)
        .objects
        .iter()
        .filter(|object| {
            object.card == SERVO
                && object.zone == Zone::Battlefield
                && object.controller == controller
        })
        .count()
}

#[test]
fn the_entry_choice_applies_replacements_to_counters_or_to_tokens() {
    let card = Card::from_name("Grizzly Bears").unwrap();
    let _fixture = fixture_rules::activate(&[(card, &FABRICATING_CREATURE)]);
    let controller = Player::P0;
    let mut game = scenario(controller);
    put(&mut game, controller, "Doubling Season", Zone::Battlefield);
    let source = spawn(&mut game, controller, card, Zone::Hand);
    cast(&mut game, source, None);
    pass_twice(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Battlefield);
    assert_eq!(game.counter_count(source, CounterKind::PlusOne), 0);
    assert_eq!(servo_count(&game, controller), 0);
    pass_twice(&mut game);
    assert!(
        matches!(game.state.pending, Pending::EffectOptional { player, .. } if player == controller)
    );
    let before = game.snapshot();
    for accept in [true, false] {
        let action = Action::ChooseOptional { accept };
        let index = game
            .legal_actions()
            .iter()
            .position(|row| *row == action)
            .unwrap();
        let mut raw = game.clone();
        let mut indexed = game.clone();
        act(&mut raw, action);
        indexed
            .apply_index(controller, game.revision(), index)
            .unwrap();
        assert_eq!(raw.snapshot(), indexed.snapshot());
        assert_eq!(
            raw.counter_count(source, CounterKind::PlusOne),
            if accept { 4 } else { 0 }
        );
        assert_eq!(servo_count(&raw, controller), if accept { 0 } else { 4 });
        raw.restore(&before).unwrap();
        assert_eq!(raw.snapshot(), before);
    }
    assert_eq!(game.snapshot(), before);
}

#[test]
fn the_entry_choice_creates_servos_if_the_source_is_gone_or_counters_are_prohibited() {
    let card = Card::from_name("Grizzly Bears").unwrap();
    let _fixture = fixture_rules::activate(&[(card, &FABRICATING_CREATURE)]);
    let controller = Player::P0;
    for prohibition in [Some("Solemnity"), Some("Blightbeetle"), None] {
        let mut game = scenario(controller);
        if let Some(prohibition) = prohibition {
            put(
                &mut game,
                controller.other(),
                prohibition,
                Zone::Battlefield,
            );
        }
        let source = spawn(&mut game, controller, card, Zone::Hand);
        cast(&mut game, source, None);
        pass_twice(&mut game);
        if prohibition.is_none() {
            let burn = put(&mut game, controller.other(), "Shock", Zone::Hand);
            if game.actor() == Some(controller) {
                act(&mut game, Action::Pass);
            }
            cast(&mut game, burn, Some(Target::Card(source)));
        }
        settle(&mut game);
        assert_eq!(
            game.object_view(source).zone,
            if prohibition.is_none() {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
        assert_eq!(game.counter_count(source, CounterKind::PlusOne), 0);
        assert_eq!(servo_count(&game, controller), 2);
    }
}

#[test]
fn colored_mana_is_immediate_and_consumes_one_energy() {
    let card = Card::from_name("Evolving Wilds").unwrap();
    let _fixture = fixture_rules::activate(&[(card, &ENERGY_LAND)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        game.state.players[player.index()].mana = [0; 6];
        let source = spawn(&mut game, player, card, Zone::Hand);
        act(&mut game, Action::PlayLand { card: source });
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].player_counter(ENERGY), 1);
        assert!(!game.object_view(source).tapped);
        let action = Action::ActivateMana {
            card: source,
            ability: 1,
            payment: [0; 6],
            counter_payment: Counters::default(),
            production: [0, 1, 0, 0, 0, 0],
        };
        let menu = game.legal_actions();
        let index = menu
            .iter()
            .position(|choice| *choice == action)
            .expect("the energy-funded blue mana activation must be offered");
        let before = game.snapshot();
        let mut indexed = game.clone();
        indexed.apply_index(player, game.revision(), index).unwrap();
        act(&mut game, action.clone());
        assert_eq!(game.snapshot(), indexed.snapshot());
        assert!(game.state.stack.is_empty());
        assert_eq!(game.state.pending, Pending::Priority);
        assert_eq!(game.state.players[player.index()].mana, [0, 1, 0, 0, 0, 0]);
        assert_eq!(game.state.players[player.index()].player_counter(ENERGY), 0);
        assert!(game.object_view(source).tapped);
        game.restore(&before).unwrap();
        assert_eq!(game.snapshot(), before);
        assert!(
            game.state.players[player.index()].try_pay_counter_cost(PlayerCounterCost {
                kind: ENERGY,
                amount: 1
            })
        );
        reject(&mut game, action);
        assert!(!game.object_view(source).tapped);
    }
}

#[test]
fn energy_funded_mana_requires_manual_preparation_before_ordinary_auto_payment() {
    let card = Card::from_name("Evolving Wilds").unwrap();
    let _fixture = fixture_rules::activate(&[(card, &ENERGY_LAND)]);
    let player = Player::P0;
    let mut game = scenario(player);
    game.state.players[player.index()].mana = [0; 6];
    let land = spawn(&mut game, player, card, Zone::Battlefield);
    let spell = put(&mut game, player, "Opt", Zone::Hand);
    game.state.players[player.index()].add_player_counter(ENERGY, 1);
    let announce = Action::AnnounceCast { card: spell };
    assert!(!game.legal_actions().contains(&announce));
    reject(&mut game, announce.clone());
    assert!(!game.object_view(land).tapped);
    assert_eq!(game.state.players[player.index()].player_counter(ENERGY), 1);
    act(
        &mut game,
        Action::ActivateMana {
            card: land,
            ability: 1,
            payment: [0; 6],
            counter_payment: Counters::default(),
            production: [0, 1, 0, 0, 0, 0],
        },
    );
    assert!(game.legal_actions().contains(&announce));
    cast(&mut game, spell, None);
    assert_eq!(game.object_view(spell).zone, Zone::Stack);
    assert_eq!(game.state.players[player.index()].player_counter(ENERGY), 0);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
}
