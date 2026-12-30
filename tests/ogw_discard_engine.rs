//! Match the declared X to a spell and one legal private payment.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::authored::{CardRules, one},
    cards::*,
    engine::*,
};

const COUNTER: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::DiscardManaValue { value: None },
                ..AdditionalCost::DISCARD
            }),
            ..ActivationCost::ZERO
        },
        one(TargetRule::ManaValueExactly {
            base: &TargetRule::SPELL,
            amount: AmountValue::ChosenX,
            value: None,
        }),
        &[Instruction::ActivationNonmanaX, Instruction::Counter],
    )],
    ..CardRules::EMPTY
};

#[test]
fn discard_and_spell_intersect_by_mana_value_including_zero() {
    let card = Card::from_name("Hill Giant").unwrap();
    let _scope = fixture_rules::activate(&[(card, &COUNTER)]);
    for (p, spell, payment, x) in [
        (Player::P0, "Ornithopter", "Island", 0),
        (Player::P1, "Grizzly Bears", "Negate", 2),
    ] {
        let caster = p.other();
        let mut g = scenario(caster);
        let source = spawn(&mut g, p, card, Zone::Battlefield);
        g.state.players[p.index()].mana = [0; 6];
        let wrong = put(&mut g, p, "Divination", Zone::Hand);
        let creature = put(&mut g, caster, spell, Zone::Hand);
        let shock = put(&mut g, caster, "Shock", Zone::Hand);
        cast(&mut g, creature, None);
        cast(&mut g, shock, Some(Target::Player(p)));
        act(&mut g, Action::Pass);
        let activation = Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        };
        assert!(!g.legal_actions().contains(&activation));
        reject(&mut g, activation.clone());
        let exact = put(&mut g, p, payment, Zone::Hand);
        act(&mut g, activation);
        assert_eq!(
            g.x_choice().unwrap().intervals,
            vec![XInterval {
                minimum: x,
                maximum: x
            }]
        );
        reject(&mut g, Action::ChooseX { value: 1 });
        act(&mut g, Action::ChooseX { value: x });
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Spell(shock),
            },
        );
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Spell(creature),
            },
        );
        if g.legal_actions().contains(&Action::FinishTargets) {
            act(&mut g, Action::FinishTargets);
        }
        for id in [exact, wrong] {
            assert!(!g.observe(caster).objects.iter().any(|o| o.id == id));
        }
        pay(&mut g);
        act(&mut g, Action::ChooseCastCost { clause: 1 });
        let bad = Action::ChooseAdditionalCost {
            object: g.object_ref(wrong),
        };
        reject(&mut g, bad);
        let cost = Action::ChooseAdditionalCost {
            object: g.object_ref(exact),
        };
        let start = g.snapshot();
        let mut fork = g.clone();
        let i = g
            .legal_actions()
            .iter()
            .position(|a| *a == cost)
            .unwrap_or_else(|| {
                panic!(
                    "pending {:?} choices {:?}",
                    g.state.pending,
                    g.legal_actions()
                )
            });
        fork.apply_index(p, g.revision(), i).unwrap();
        act(&mut g, cost);
        assert_eq!(fork.snapshot(), g.snapshot());
        assert_eq!(g.state.stack.last().unwrap().x, Some(x));
        assert_eq!(g.object_view(exact).zone, Zone::Graveyard);
        assert_eq!(g.object_view(wrong).zone, Zone::Hand);
        settle(&mut g);
        assert_eq!(g.object_view(creature).zone, Zone::Graveyard);
        assert_eq!(g.state.players[p.index()].life, 18);
        fork.restore(&start).unwrap();
        assert_eq!(fork.object_view(exact).zone, Zone::Hand);
        assert_eq!(fork.snapshot(), start);
    }
}

#[test]
fn hand_deficit_looks_after_casting_and_rechecks_on_resolution() {
    const REFILL: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        triggers: &[TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::at_most(StatValue::ControllerHandSize, 6),
                event: &TriggerCondition::SelfCast,
            },
            &[Instruction::Draw(
                PlayerSet::Controller,
                AmountValue::ControllerHandDeficit(7),
            )],
        )],
        ..CardRules::EMPTY
    };
    let _scope = fixture_rules::activate(&[(Card::HillGiant, &REFILL)]);
    let p = Player::P0;
    for initial in [3, 6, 7] {
        let mut g = scenario(p);
        let spell = spawn(&mut g, p, Card::HillGiant, Zone::Hand);
        for _ in 0..initial {
            put(&mut g, p, "Forest", Zone::Hand);
        }
        cast(&mut g, spell, None);
        assert_eq!(g.state.stack.len(), if initial == 7 { 1 } else { 2 });
        assert_eq!(g.hand_count(p), initial);
        if initial < 7 {
            let mut full = g.clone();
            full.draw_many(p, 7 - initial as u128);
            assert!(full.counter_stack_item(full.state.stack[0].id, false));
            settle(&mut full);
            assert_eq!(full.hand_count(p), 7);
            assert_eq!(
                full.state.players[p.index()].cards_drawn_this_turn,
                7 - initial as u64
            );
        }
        settle(&mut g);
        assert_eq!(g.hand_count(p), 7);
        assert_eq!(g.object_view(spell).zone, Zone::Battlefield);
    }
}

#[test]
fn exact_discard_price_survives_a_spell_copy_and_retargeting_the_counter_ability() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &COUNTER)]);
    let p = Player::P0;
    let q = p.other();
    let mut g = scenario(p);
    let source = spawn(&mut g, q, Card::HillGiant, Zone::Battlefield);
    let material = put(&mut g, q, "Day of Judgment", Zone::Hand);
    let teacher = put(&mut g, p, "Teach by Example", Zone::Hand);
    cast(&mut g, teacher, None);
    settle(&mut g);
    let spell = put(&mut g, p, "Mind Spring", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    act(&mut g, Action::ChooseX { value: 2 });
    pay(&mut g);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    let copy = g.state.stack.last().unwrap();
    assert!(copy.is_copy);
    assert_eq!(copy.mana_value(), 4);
    let copied = copy.id;
    let shock = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, shock, Some(Target::Player(q)));
    act(&mut g, Action::Pass);
    act(
        &mut g,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    reject(&mut g, Action::ChooseX { value: 2 });
    act(&mut g, Action::ChooseX { value: 4 });
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Stack(copied),
        },
    );
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(&mut g, Action::FinishTargets);
    }
    pay(&mut g);
    act(&mut g, Action::ChooseCastCost { clause: 1 });
    let object = g.object_ref(material);
    act(&mut g, Action::ChooseAdditionalCost { object });
    let ability = g.state.stack.last().unwrap().id;
    let mut original = g.clone();
    act(&mut original, Action::Pass);
    act(&mut original, Action::Pass);
    assert!(!original.state.stack.iter().any(|s| s.id == copied));
    assert_eq!(original.object_view(spell).zone, Zone::Stack);
    act(&mut g, Action::Pass);
    let bend = put(&mut g, p, "Bolt Bend", Zone::Hand);
    cast(&mut g, bend, Some(Target::Stack(ability)));
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    let redirect = |id| Action::SetStackTarget {
        index: 0,
        target: Target::Spell(id),
    };
    reject(&mut g, redirect(shock));
    crate::iko::branch(&mut g, redirect(spell));
    if g.legal_actions().contains(&Action::FinishStackTargets) {
        act(&mut g, Action::FinishStackTargets);
    }
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    assert!(g.state.stack.iter().any(|s| s.id == copied));
    assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.hand_count(p), 2);
    assert_eq!(g.state.players[q.index()].life, 18);
    assert_eq!(g.object_view(material).zone, Zone::Graveyard);
}
