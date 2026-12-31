use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const BALLISTA: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Any)),
        &[
            Instruction::Damage {
                amount: AmountValue::Fixed(1),
                mode: DamageMode::Record(DamageRecord::Permanents),
            },
            Instruction::PreventDamagedCreaturesBlockingThisTurn,
        ],
    ),
    ..CardRules::EMPTY
};
const REDIRECT: ReplacementSpec = ReplacementSpec::RedirectControlledDamageToSource;
const INTERCEPT: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, REDIRECT)],
    }],
    ..CardRules::EMPTY
};
const ECHO: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PermanentDamaged {
            relation: CastRelation::You,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::DamagePlayers(
            PlayerSet::Opponent,
            AmountValue::DamageReceivedAmount,
        )],
    }],
    ..CardRules::EMPTY
};
const TWO: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Any),
            TargetSpec::one(TargetRule::Any),
        ]),
        &[Instruction::DamageByGroup { first: 1, other: 2 }],
    ),
    ..CardRules::EMPTY
};

const DISTINCT_CREATURE: TargetRule = TargetRule::Grouped {
    base: &TargetRule::CREATURE,
    constraint: TargetGroupConstraint::DistinctOccurrences,
};
const THREE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[TargetSpec::one(DISTINCT_CREATURE); 3]),
        &[Instruction::DamageByGroupAmounts {
            amounts: &[2, 3, 4],
            exile_if_dies: Some(DamageExile::Creatures),
        }],
    ),
    ..CardRules::EMPTY
};
const COLORLESS_HIT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
        &[
            Instruction::Damage {
                amount: AmountValue::Fixed(1),
                mode: DamageMode::Record(DamageRecord::ColorlessCreatures),
            },
            Instruction::TapDamagedPermanents,
        ],
    ),
    ..CardRules::EMPTY
};

fn blocker_choices(game: &mut Game, attacker: CardId) -> Vec<Action> {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(game, Action::Attack { card: attacker });
    act(game, Action::FinishAttackers);
    act(game, Action::Pass);
    act(game, Action::Pass);
    game.legal_actions()
}

#[test]
fn only_the_creature_actually_dealt_damage_is_unable_to_block_after_redirection_or_prevention() {
    let _rules =
        fixture_rules::activate(&[(Card::Shock, &BALLISTA), (Card::HillGiant, &INTERCEPT)]);
    let p = Player::P1;
    let mut root = scenario(p);
    let attacker = put(&mut root, p, "Grizzly Bears", Zone::Battlefield);
    let original = put(&mut root, p.other(), "Bear Cub", Zone::Battlefield);
    let ping = put(&mut root, p, "Shock", Zone::Hand);
    for prevention in [false, true] {
        let mut game = root.clone();
        if prevention {
            game.add_counter(original, CounterKind::Shield, 1);
        }
        cast(&mut game, ping, Some(Target::Card(original)));
        settle(&mut game);
        assert_eq!(
            game.object_view(original).damage,
            if prevention { 0 } else { 1 }
        );
        let block = Action::Block {
            blocker: original,
            attacker,
        };
        assert_eq!(
            blocker_choices(&mut game, attacker).contains(&block),
            prevention
        );
    }
    let intercept = put(&mut root, p.other(), "Hill Giant", Zone::Battlefield);
    cast(&mut root, ping, Some(Target::Card(original)));
    settle(&mut root);
    assert_eq!(root.object_view(original).damage, 0);
    assert_eq!(root.object_view(intercept).damage, 1);
    let mut returned = root.clone();
    returned.move_object(intercept, Zone::Hand);
    returned.move_object(intercept, Zone::Battlefield);
    assert!(
        blocker_choices(&mut returned, attacker).contains(&Action::Block {
            blocker: intercept,
            attacker
        })
    );
    let choices = blocker_choices(&mut root, attacker);
    assert!(choices.contains(&Action::Block {
        blocker: original,
        attacker
    }));
    assert!(!choices.contains(&Action::Block {
        blocker: intercept,
        attacker
    }));
}

#[test]
fn simultaneous_creature_and_planeswalker_damage_each_produce_their_own_echo() {
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Bear Cub").unwrap(), &ECHO),
        (Card::Divination, &TWO),
    ]);
    let p = Player::P0;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let walker = put(&mut game, p, "Liliana of the Veil", Zone::Battlefield);
    game.add_counter(walker, CounterKind::Loyalty, 5);
    let spell = put(&mut game, p, "Divination", Zone::Hand);
    announce(
        &mut game,
        spell,
        &[Target::Card(source), Target::Card(walker)],
    );
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut game, |a| matches!(a, Action::PutTrigger { .. }));
    }
    let mut amounts: Vec<_> = game
        .state
        .stack
        .iter()
        .map(|item| {
            let damaged = item.damage_received.as_ref().unwrap();
            (damaged.recipient.card, damaged.amount)
        })
        .collect();
    amounts.sort_unstable();
    assert_eq!(amounts, vec![(source, 1), (walker, 2)]);
    game.move_object(source, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.state.players[p.other().index()].life, 17);
}

#[test]
fn fixed_distinct_target_groups_keep_damage_and_actual_hit_exile_after_a_target_leaves() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &THREE)]);
    let p = Player::P0;
    let mut root = scenario(p);
    let spell = put(&mut root, p, "Divination", Zone::Hand);
    let three = put(&mut root, p.other(), "Colossal Dreadmaw", Zone::Battlefield);
    let four = put(&mut root, p.other(), "Hill Giant", Zone::Battlefield);
    let start = Action::AnnounceCast { card: spell };
    reject(&mut root, start.clone());
    let two = put(&mut root, p.other(), "Bear Cub", Zone::Battlefield);
    root.add_counter(two, CounterKind::Shield, 1);
    let bounce = put(&mut root, p, "Unsummon", Zone::Hand);
    let destroy = put(&mut root, p, "Murder", Zone::Hand);

    let choose_creature = |id| Action::ChooseTarget {
        target: Target::Card(id),
    };
    act(&mut root, start);
    act(&mut root, choose_creature(two));
    reject(&mut root, choose_creature(two));
    act(&mut root, choose_creature(three));
    reject(&mut root, choose_creature(two));
    reject(&mut root, choose_creature(three));
    act(&mut root, choose_creature(four));
    if root.legal_actions().contains(&Action::FinishTargets) {
        act(&mut root, Action::FinishTargets);
    }
    pay(&mut root);
    for respond in [false, true] {
        let mut game = root.clone();
        if respond {
            cast(&mut game, bounce, Some(Target::Card(three)));
        }
        settle(&mut game);
        if respond {
            assert_eq!(game.object_view(three).zone, Zone::Hand);
        } else {
            assert_eq!(game.object_view(three).damage, 3);
        }
        assert_eq!(game.object_view(four).zone, Zone::Exile);
        assert_eq!(game.counter_count(two, CounterKind::Shield), 0);
        assert_eq!(game.object_view(two).damage, 0);
        cast(&mut game, destroy, Some(Target::Card(two)));
        settle(&mut game);
        assert_eq!(game.object_view(two).zone, Zone::Graveyard);
    }
}

#[test]
fn a_copied_damage_batch_preserves_its_group_amounts_and_requires_distinct_final_targets() {
    const COPY: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::SPELL)),
            &[Instruction::CopyTargetSpell {
                group: 0,
                retarget: true,
                exceptions: CopyExceptions::NONE,
            }],
        ),
        ..CardRules::EMPTY
    };
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(Card::Divination, &THREE), (opt, &COPY)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let spell = put(&mut game, p, "Divination", Zone::Hand);
    let copy = spawn(&mut game, p, opt, Zone::Hand);
    let two = put(&mut game, p.other(), "Colossal Dreadmaw", Zone::Battlefield);
    let three = put(&mut game, p.other(), "Colossal Dreadmaw", Zone::Battlefield);
    let four = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    let replacement = put(&mut game, p.other(), "Steel Wall", Zone::Battlefield);
    announce(&mut game, spell, &[two, three, four].map(Target::Card));
    cast(&mut game, copy, Some(Target::Spell(spell)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let replace_first = |id| Action::SetStackTarget {
        index: 0,
        target: Target::Card(id),
    };
    act(&mut game, replace_first(three));
    reject(&mut game, Action::FinishStackTargets);
    act(&mut game, replace_first(replacement));
    act(&mut game, Action::FinishStackTargets);
    settle(&mut game);
    assert_eq!(game.object_view(replacement).damage, 2);
    assert_eq!(game.object_view(two).damage, 2);
    assert_eq!(game.object_view(three).zone, Zone::Exile);
    assert_eq!(game.object_view(four).zone, Zone::Exile);
}

#[test]
fn damage_taps_the_exact_colorless_creature_hit_after_prevention_and_redirection() {
    let wall = Card::from_name("Steel Wall").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::Shock, &COLORLESS_HIT),
        (wall, &INTERCEPT),
        (Card::HillGiant, &INTERCEPT),
    ]);
    let p = Player::P1;
    for (redirect, shield) in [
        (None, false),
        (None, true),
        (Some("Steel Wall"), false),
        (Some("Hill Giant"), false),
    ] {
        let mut game = scenario(p);
        let spell = put(&mut game, p, "Shock", Zone::Hand);
        let target = put(&mut game, p.other(), "Ornithopter", Zone::Battlefield);
        if shield {
            game.add_counter(target, CounterKind::Shield, 1);
        }
        let intercept = redirect.map(|name| put(&mut game, p.other(), name, Zone::Battlefield));
        cast(&mut game, spell, Some(Target::Card(target)));
        settle(&mut game);
        let original = game.object_view(target);
        let original_hit = redirect.is_none() && !shield;
        assert_eq!(original.damage, i128::from(original_hit));
        assert_eq!(original.tapped, original_hit);
        if let Some(intercept) = intercept {
            let actual = game.object_view(intercept);
            assert_eq!(actual.damage, 1);
            assert_eq!(actual.tapped, redirect == Some("Steel Wall"));
        }
    }
}
