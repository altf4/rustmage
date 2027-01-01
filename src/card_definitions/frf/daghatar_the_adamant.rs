use ChoiceColor::{Black, Green};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    keywords: Keywords::VIGILANCE,
    extras: &CardExtras {
        fixed_entry_counters: &[(CounterKind::PlusOne, 4)],
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            alternatives: &[
                ManaCost::with_symbols(1, &[Black, Green]),
                ManaCost::with_symbols(1, &[Green, Green]),
            ],
            ..ActivationCost::mana(ManaCost::with_symbols(1, &[Black, Black]))
        },
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::CREATURE),
            TargetSpec::one(TargetRule::Grouped {
                base: &TargetRule::CREATURE,
                constraint: TargetGroupConstraint::OtherThanGroup(0),
            }),
        ]),
        &[Instruction::MoveCounterBetweenTargets {
            from: 0,
            to: 1,
            kind: CounterKind::PlusOne,
        }],
    )],
    ..CardRules::EMPTY
};
