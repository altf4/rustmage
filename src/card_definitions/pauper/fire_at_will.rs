pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::AttackingOrBlocking,
            },
            min: 1,
            max: 3,
        }),
        &[Instruction::DamageDivided {
            total: AmountValue::Fixed(3),
            remember_creatures: false,
        }],
    ),
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost {
                colored: [1, 0, 0, 2, 0, 0],
                generic: 0,
            },
            ManaCost {
                colored: [2, 0, 0, 1, 0, 0],
                generic: 0,
            },
            ManaCost {
                colored: [3, 0, 0, 0, 0, 0],
                generic: 0,
            },
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
