//! Explicit immediate mana follow-ups and the boundary of a later rollback.
use crate::{eld::branch, support::*};
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const P: Player = Player::P0;
const GREEN: Mana = [0, 0, 0, 0, 1, 0];
const TWO: Mana = [0, 0, 0, 0, 2, 0];
const TAP: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost {
        tap: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[],
    cycling: false,
    exhaust: false,
    once_per_turn: false,
    sorcery: false,
};
const SOURCE: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        program: &[
            Instruction::AddMana(ManaProduction::Fixed(TWO)),
            Instruction::GainLife(PlayerSet::Controller, 2),
        ],
        ..TAP
    }],
    ..CardRules::EMPTY
};
const GUARDED: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        program: &[Instruction::AddMana(ManaProduction::Fixed(GREEN))],
        guard: ActivationGuard::LifeAboveStarting(3),
        ..TAP
    }],
    ..CardRules::EMPTY
};
const DOUBLE: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::LifeGainDouble],
    }],
    ..CardRules::EMPTY
};

fn tap(card: CardId, production: Mana) -> Action {
    Action::ActivateMana {
        card,
        ability: 0,
        counter_payment: Counters::default(),
        payment: [0; 6],
        production,
    }
}

#[test]
fn tapping_for_mana_gains_life_before_the_cast_and_survives_rollback() {
    let lantern = Card::from_name("Soul-Guide Lantern").unwrap();
    let boots = Card::from_name("Swiftfoot Boots").unwrap();
    let arena = Card::from_name("Phyrexian Arena").unwrap();
    let _rules =
        fixture_rules::activate(&[(lantern, &SOURCE), (boots, &GUARDED), (arena, &DOUBLE)]);
    let mut game = scenario(P);
    let source = spawn(&mut game, P, lantern, Zone::Battlefield);
    let second = spawn(&mut game, P, boots, Zone::Battlefield);
    let spell = put(&mut game, P, "Drover Grizzly", Zone::Hand);
    game.state.players[0].mana = [0; 6];
    let mut normal = game.clone();
    branch(&mut normal, tap(source, TWO));
    assert_eq!(normal.state.players[0].life, 22);
    assert_eq!(normal.state.players[0].mana, TWO);
    assert!(normal.state.stack.is_empty());
    reject(&mut game, Action::AnnounceCast { card: spell });
    spawn(&mut game, P, arena, Zone::Battlefield);
    let mut no_gain = game.clone();
    no_gain.state.players[0].cannot_gain_life_until_cleanup = true;
    reject(&mut no_gain, Action::AnnounceCast { card: spell });
    branch(&mut no_gain, tap(source, TWO));
    assert_eq!(no_gain.state.players[0].life, 20);
    assert_eq!(no_gain.state.players[0].mana, TWO);
    // The tap with a life-gain instruction belongs to the player at
    // priority. Only the subsequent ordinary tap belongs to the cast.
    reject(&mut game, Action::AnnounceCast { card: spell });
    reject(&mut game, tap(second, GREEN));
    branch(&mut game, tap(source, TWO));
    assert_eq!(game.state.players[0].life, 24);
    game.state.cast_rollback = Some(Box::new(cast_rollback::CastRollback::new(
        game.state.clone(),
        P,
        spell,
    )));
    branch(&mut game, Action::AnnounceCast { card: spell });
    branch(&mut game, tap(second, GREEN));
    let mut rollback = game.clone();
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Battlefield);
    assert_eq!(game.state.players[0].life_gain_events_this_turn, 1);
    rollback.finish_cast_rollback(false);
    for keep in [false, true] {
        let mut child = rollback.clone();
        branch(&mut child, Action::ChooseManaRollback { keep });
        assert_eq!(child.state.players[0].life, 24);
        assert_eq!(child.state.players[0].life_gain_events_this_turn, 1);
        assert_eq!(
            child.state.players[0].mana,
            if keep { [0, 0, 0, 0, 3, 0] } else { TWO }
        );
        assert!(child.object_view(source).tapped);
        assert_eq!(child.object_view(second).tapped, keep);
        assert_eq!(child.object_view(spell).zone, Zone::Hand);
    }
}

#[test]
fn a_live_food_subtype_can_pay_for_mana_before_another_payment() {
    const ABILITY: CardRules = CardRules {
        effect: Effect::Creature(0, 2),
        activated: &[ActivatedAbility {
            cost: ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::Sacrifice,
                    filter: SacrificeFilter {
                        subtype: Some("Food"),
                        kinds: 0,
                        tokens: None,
                        other: false,
                        source_only: false,
                        nonland: false,
                        artifact_enchantment_or_token: false,
                        keywords: Keywords::NONE,
                    },
                }),
                ..TAP.cost
            },
            program: &[Instruction::AddMana(ManaProduction::any_color(1))],
            ..TAP
        }],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &ABILITY)]);
    let mut game = scenario(P);
    let source = spawn(&mut game, P, Card::GrizzlyBears, Zone::Battlefield);
    let spell = put(&mut game, P, "Opt", Zone::Hand);
    let other = put(&mut game, P.other(), "Candy Trail", Zone::Battlefield);
    let nonfood = put(&mut game, P, "Swiftfoot Boots", Zone::Battlefield);
    game.state.players[0].mana = [0; 6];
    let start = Action::AnnounceCast { card: spell };
    reject(&mut game, start.clone());
    let food = put(&mut game, P, "Candy Trail", Zone::Battlefield);
    game.state.objects[food as usize].tapped = true;
    game.state.objects[source as usize].summoning_sick = true;
    reject(&mut game, start.clone());
    game.state.objects[source as usize].summoning_sick = false;
    reject(&mut game, start.clone());
    let blue = [0, 1, 0, 0, 0, 0];
    for production in [[0; 6], blue] {
        let mut child = game.clone();
        branch(
            &mut child,
            Action::AnnounceMana {
                card: source,
                ability: 0,
                counter_payment: Counters::default(),
                production,
            },
        );
        for wrong in [other, nonfood] {
            let object = child.object_ref(wrong);
            reject(&mut child, Action::ChooseAdditionalCost { object });
        }
        let object = child.object_ref(food);
        branch(&mut child, Action::ChooseAdditionalCost { object });
        assert!(!child.object_view(source).tapped);
        assert_eq!(child.object_view(food).zone, Zone::Battlefield);
        pay(&mut child);
        if production == [0; 6] {
            branch(&mut child, Action::ChooseMana { production: blue });
        }
        assert_eq!(child.object_view(food).zone, Zone::Graveyard);
        assert!(child.object_view(source).tapped);
        assert_eq!(child.state.players[0].mana, blue);
        assert!(child.state.stack.is_empty());
        branch(&mut child, start.clone());
        branch(&mut child, Action::PayCosts { payment: blue });
        assert_eq!(child.object_view(spell).zone, Zone::Stack);
    }
}
