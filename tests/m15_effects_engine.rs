//! Damage received, exact prevention recipients and ordering of replacement effects.

use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{
        authored::{CardRules, one},
        *,
    },
    engine::*,
};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn damage(game: &mut Game, events: &[DamageEvent]) {
    game.apply_damage_batch(events);
    assert!(!game.advance_replacements(false));
    game.state_based_actions();
    game.prepare_triggers();
}

fn choose_and_restore(game: &mut Game, action: Action) {
    let index = game
        .legal_actions()
        .iter()
        .position(|candidate| *candidate == action)
        .unwrap();
    let mut restored = scenario(Q);
    restored.restore(&game.snapshot()).unwrap();
    restored
        .apply_index(restored.actor().unwrap(), restored.revision(), index)
        .unwrap();
    act(game, action);
    assert_eq!(restored.snapshot(), game.snapshot());
}

#[test]
fn combat_received_tracks_one_total_per_batch_and_survives_lethal_damage() {
    const WALL: CardRules = CardRules {
        effect: Effect::Creature(0, 4),
        keywords: Keywords::DEFENDER,
        triggers: &[TriggeredAbility::untargeted(
            TriggerCondition::SelfCombatDamaged,
            &[Instruction::GainLife(
                PlayerSet::Controller,
                AmountValue::DamageReceivedAmount,
            )],
        )],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &WALL)]);
    let mut game = scenario(Q);
    let wall = spawn(&mut game, P, Card::GrizzlyBears, Zone::Battlefield);
    let red = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let green = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let hit = |id, amount, combat| DamageEvent {
        source: game.damage_source(id),
        target: Target::Card(wall),
        amount,
        combat,
        preventable: true,
    };
    let events = [hit(red, 3, true), hit(green, 2, true), hit(green, 1, false)];
    let mut split = game.clone();
    damage(&mut split, &events[2..]);
    assert!(split.state.stack.is_empty());
    damage(&mut split, &events[1..2]);
    settle(&mut split);
    assert_eq!(split.state.players[P.index()].life, 22);
    damage(&mut split, &events[..1]);
    settle(&mut split);
    assert_eq!(split.state.players[P.index()].life, 25);

    let mut protected = game.clone();
    protected.state.objects[wall as usize].gained_keywords = Keywords::PROTECTION_RED;
    damage(&mut protected, &events);
    settle(&mut protected);
    assert!(protected.on_battlefield(wall));
    assert_eq!(protected.state.players[P.index()].life, 22);

    damage(&mut game, &events);
    assert_eq!(game.object_view(wall).zone, Zone::Graveyard);
    assert_eq!(game.state.stack.len(), 1);
    assert_eq!(
        game.state.stack[0].damage_received.as_ref().unwrap().amount,
        5
    );
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 25);
}

const COLOR_SHIELD: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[
            Instruction::ChooseColor,
            Instruction::PreventChosenColorDamageToTargetsThisTurn,
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn chosen_color_tracks_exact_recipients_live_sources_and_expiration() {
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(opt, &COLOR_SHIELD)]);
    for player in [P, Q] {
        let mut game = scenario(P);
        let creature = put(&mut game, player, "Aegis Turtle", Zone::Battlefield);
        let first = spawn(&mut game, P, opt, Zone::Hand);
        let second = spawn(&mut game, P, opt, Zone::Hand);
        for (shield, target) in [
            (first, Target::Card(creature)),
            (second, Target::Player(player)),
        ] {
            cast(&mut game, shield, Some(target));
            act(&mut game, Action::Pass);
            act(&mut game, Action::Pass);
            for color in ChoiceColor::ALL {
                assert!(
                    game.legal_actions()
                        .contains(&Action::ChooseResolutionColor { color })
                );
            }
            choose_and_restore(
                &mut game,
                Action::ChooseResolutionColor {
                    color: ChoiceColor::Red,
                },
            );
        }
        game.change_controller(game.object_ref(creature), player.other());
        let red = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
        let green = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
        let hit = |source, target, combat, preventable| DamageEvent {
            source,
            target,
            amount: 1,
            combat,
            preventable,
        };
        let red = game.damage_source(red);
        let green = game.damage_source(green);
        let events = [
            hit(red, Target::Card(creature), true, true),
            hit(red, Target::Player(player), false, true),
            hit(red, Target::Player(player.other()), false, true),
            hit(red, Target::Player(player), false, false),
            hit(green, Target::Card(creature), false, true),
        ];
        damage(&mut game, &events);
        assert_eq!(game.object_view(creature).damage, 1);
        assert_eq!(game.state.players[player.index()].life, 19);
        assert_eq!(game.state.players[player.other().index()].life, 19);
        let old = game.object_ref(creature);
        let blink = put(&mut game, P, "Momentary Blink", Zone::Hand);
        if player == P {
            game.change_controller(game.object_ref(creature), P);
        }
        cast(&mut game, blink, Some(Target::Card(creature)));
        settle(&mut game);
        assert_ne!(game.object_ref(creature), old);
        damage(&mut game, &events[..2]);
        assert_eq!(game.object_view(creature).damage, 1);
        assert_eq!(game.state.players[player.index()].life, 19);
        game.finish_cleanup();
        damage(&mut game, &events[1..2]);
        assert_eq!(game.state.players[player.index()].life, 18);
    }
}
