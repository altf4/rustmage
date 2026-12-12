//! Simultaneous damage across independent target groups uses one frozen source receipt.
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const REACTOR: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::LIFELINK,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 4,
            mana_component: true,
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cycling: false,
        exhaust: false,
        sorcery: false,
        once_per_turn: false,
        targets: TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Player {
                opponent_only: false,
            }),
            TargetSpec {
                rule: TargetRule::Creature,
                min: 0,
                max: 1,
            },
        ]),
        program: &[Instruction::DamageAllTargetsScaled(
            AmountValue::SourceCounterQuantity(CounterKind::Charge),
        )],
    }],
    ..CardRules::EMPTY
};

#[test]
fn sacrifice_damage_to_two_recipients_gains_life_once_and_rechecks_each_target() {
    let source_card = Card::from_name("Burnished Hart").unwrap();
    let _rules = fixture_rules::activate(&[(source_card, &REACTOR)]);
    let p = Player::P1;
    let mut base = scenario(p);
    base.state.players[p.index()].mana = [0, 0, 0, 0, 0, 4];
    let source = spawn(&mut base, p, source_card, Zone::Battlefield);
    base.add_counter(source, CounterKind::Charge, 2);
    let witness = put(&mut base, p, "Ajani's Pridemate", Zone::Battlefield);
    let victim = put(&mut base, p.other(), "Hill Giant", Zone::Battlefield);
    act(
        &mut base,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(
        &mut base,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    let before_optional = base.snapshot();
    for (choose_creature, shield_player, blink_creature) in [
        (true, false, false),
        (true, true, false),
        (true, false, true),
        (true, true, true),
        (false, false, false),
    ] {
        base.restore(&before_optional).unwrap();
        if choose_creature {
            act(
                &mut base,
                Action::ChooseTarget {
                    target: Target::Card(victim),
                },
            );
        }
        if base.legal_actions().contains(&Action::FinishTargets) {
            act(&mut base, Action::FinishTargets);
        }
        let payment = base
            .legal_actions()
            .into_iter()
            .find(|a| matches!(a, Action::PayCosts { .. }))
            .expect("pay the sacrifice ability");
        let index = base
            .legal_actions()
            .iter()
            .position(|a| a == &payment)
            .unwrap();
        let mut indexed = base.clone();
        indexed.apply_index(p, indexed.revision(), index).unwrap();
        act(&mut base, payment);
        assert_eq!(indexed.snapshot(), base.snapshot());
        assert_eq!(base.object_view(source).zone, Zone::Graveyard);
        if shield_player {
            put(
                &mut base,
                p.other(),
                "Metropolis Reformer",
                Zone::Battlefield,
            );
        }
        if blink_creature {
            base.move_object(victim, Zone::Exile);
            base.move_object(victim, Zone::Battlefield);
        }
        settle(&mut base);
        let player_hit = !shield_player;
        let creature_hit = choose_creature && !blink_creature;
        assert_eq!(
            base.state.players[p.index()].life,
            20 + 2 * (i128::from(player_hit) + i128::from(creature_hit))
        );
        assert_eq!(
            base.state.players[p.other().index()].life,
            20 - 2 * i128::from(player_hit)
        );
        assert_eq!(
            base.object_view(victim).damage,
            2 * i128::from(creature_hit)
        );
        assert_eq!(
            base.counter_count(witness, CounterKind::PlusOne),
            u64::from(player_hit || creature_hit)
        );
    }
}

const SAME_CREATURE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Creature),
            TargetSpec::one(TargetRule::Creature),
        ]),
        &[Instruction::DamageAllTargetsScaled(AmountValue::Fixed(2))],
    ),
    ..CardRules::EMPTY
};

#[test]
fn a_repeated_recipient_takes_the_sum_as_one_preventable_event() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &SAME_CREATURE)]);
    let p = Player::P0;
    let mut base = scenario(p);
    let victim = put(&mut base, p.other(), "Shivan Dragon", Zone::Battlefield);
    let spell = put(&mut base, p, "Shock", Zone::Hand);
    act(&mut base, Action::AnnounceCast { card: spell });
    for _ in 0..2 {
        act(
            &mut base,
            Action::ChooseTarget {
                target: Target::Card(victim),
            },
        );
    }
    if base.legal_actions().contains(&Action::FinishTargets) {
        act(&mut base, Action::FinishTargets);
    }
    pay(&mut base);
    for shield in [false, true] {
        let mut g = base.clone();
        if shield {
            g.add_counter(victim, CounterKind::Shield, 1);
        }
        settle(&mut g);
        assert_eq!(g.counter_count(victim, CounterKind::Shield), 0);
        assert_eq!(g.object_view(victim).damage, if shield { 0 } else { 4 });
    }
}
