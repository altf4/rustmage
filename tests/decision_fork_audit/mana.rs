use super::*;

pub(super) fn exercise(audit: &mut Audit) {
    nested_payment(audit);
    waiting_trigger(audit);
    variable_cost(audit);
    expiry(audit);
    let mut t = Deal::new(&[])
        .companion("Keruga, the Macrosage")
        .begin(audit);
    t.act(Action::ChooseCompanion { index: Some(0) });
    t.act(Action::ChooseCompanion { index: None });
    t.open();
    t.act(Action::BeginCompanion);
    t.mana();
    t.act(Action::AbortCompanion);
    t.act(Action::ChooseManaRollback { keep: true });
}

fn nested_payment(audit: &mut Audit) {
    const SOURCE: CardRules = CardRules {
        activated: &[ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            ..ability(&[Instruction::AddMana(ManaProduction::Fixed([
                1, 0, 0, 0, 2, 0,
            ]))])
        }],
        ..opener(1, 1)
    };
    let mut t = Deal::new(&["Nyxborn Courser", "Unknown Shores", "Hill Giant"])
        .rules("Hill Giant", &SOURCE)
        .begin(audit);
    t.act(Action::Keep);
    t.act(Action::Keep);
    let generator = t.id("Hill Giant");
    t.pick(|a| matches!(a, Action::BeginOnBattlefield { object } if object.card == generator));
    t.act(Action::FinishOpeningHand);
    t.open();
    t.land("Unknown Shores");
    t.pick(|a| matches!(a, Action::ActivateMana { card, .. } if *card == generator));
    t.announce("Nyxborn Courser");
    let white = [1, 0, 0, 0, 0, 0];
    let green = [0, 0, 0, 0, 1, 0];
    t.act(Action::AnnounceMana {
        card: t.id("Unknown Shores"),
        ability: 1,
        counter_payment: Counters::default(),
        production: white,
    });
    // Both pay for the filter. Spending white would strand its parent,
    // which needs two white after the filter resolves.
    let domain = t.game().legal_action_space().mana_payment.unwrap();
    assert!(domain.contains(white) && domain.contains(green));
    t.reject(Action::PayCosts { payment: white });
    t.act(Action::PayCosts { payment: green });
    t.pay();
}

// The mana resolves immediately. The tap trigger cannot go on the stack
// until payment completes, and must survive a fork of the payment itself.
fn waiting_trigger(audit: &mut Audit) {
    const SOURCE: CardRules = CardRules {
        activated: &[ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            ..ability(&[Instruction::AddMana(ManaProduction::Fixed([1; 6]))])
        }],
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::SelfBecomesTapped,
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
        }],
        ..opener(1, 1)
    };
    let mut t = Deal::new(&["Opt", "Hill Giant"])
        .rules("Hill Giant", &SOURCE)
        .begin(audit);
    t.open();
    let source = t.id("Hill Giant");
    t.announce("Opt");
    t.pick(|a| matches!(a, Action::ActivateMana { card, .. } if *card == source));
    assert_eq!(t.game().state.pending_triggers.len(), 1);
    assert_eq!(t.kind(), K::PayCosts);
    t.pay();
    assert_eq!(t.game().observe(P0).stack.len(), 2);
    t.pass();
    let view = t.game().observe(P0);
    assert_eq!(view.players[0].life, 21);
    assert_eq!(view.stack.len(), 1);
}

fn variable_cost(audit: &mut Audit) {
    const SPLIT: CardRules = spell(&[Instruction::AddManaSplitScaled {
        first: ChoiceColor::Blue,
        second: ChoiceColor::Green,
        amount: AmountValue::Fixed(200),
    }]);
    const TAGGED: CardRules = CardRules {
        activated: &[ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            ..ability(&[Instruction::AddMana(ManaProduction::Tagged {
                production: &ManaProduction::Fixed([0, 180, 0, 0, 0, 0]),
                quality: &ManaQuality {
                    restriction: ManaRestriction::Unrestricted,
                    spell_bonus: ManaSpellBonus::None,
                    retention: ManaRetention::Turn,
                },
            })])
        }],
        ..opener(2, 2)
    };
    const X: CardRules = CardRules {
        extras: &CardExtras {
            x_symbols: 1,
            ..CardExtras::EMPTY
        },
        ..spell(&[Instruction::GainLifeScaled(
            PlayerSet::Controller,
            AmountValue::ChosenX,
        )])
    };
    let mut t = Deal::new(&["Opt", "Shock", "Grizzly Bears"])
        .rules("Opt", &SPLIT)
        .rules("Shock", &X)
        .rules("Grizzly Bears", &TAGGED)
        .start(audit);
    t.resolve("Opt");
    let split = |b, g| Action::ChooseMana {
        production: [0, b, 0, 0, g, 0],
    };
    t.raw(split(117, 83), split(117, 84));
    t.act(split(200, 0));
    t.pick(|a| matches!(a, Action::ActivateMana { .. }));
    t.announce("Shock");
    let maximum = t.game().x_choice().unwrap().intervals[0].maximum;
    t.raw(
        Action::ChooseX { value: 90 },
        Action::ChooseX { value: maximum + 1 },
    );
    let x = maximum / 2;
    t.act(Action::ChooseX { value: x });
    let pay = |blue| Action::PayCosts {
        payment: [8, blue, 0, 1, 0, 0],
    };
    t.raw(pay(x - 8), pay(x - 9));
    t.pay();
    let range = t.game().legal_action_space().mana_lot_spend.unwrap();
    let spend = |amount| Action::ChooseManaLotSpend { amount };
    t.raw(spend(range.minimum + 17), spend(range.maximum + 1));
    t.first(K::ManaLotSpend);
}

fn expiry(audit: &mut Audit) {
    const PROVIDER: CardRules = CardRules {
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[
                StaticAbilityFragment::ExpiringManaBecomesBlack,
                StaticAbilityFragment::ExpiringManaBecomesRed,
            ],
        }],
        ..opener(2, 2)
    };
    let mut t = Deal::new(&["Bear Cub"])
        .rules("Bear Cub", &PROVIDER)
        .start(audit);
    t.pass();
    t.first(K::ManaExpiryReplacement);
}
