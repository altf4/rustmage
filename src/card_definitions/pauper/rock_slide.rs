pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Filtered {
                base: &TargetRule::Filtered {
                    base: &TargetRule::Creature,
                    predicate: &TargetPredicate::AttackingOrBlocking,
                },
                predicate: &TargetPredicate::WithoutKeyword(Keywords::FLYING),
            },
            min: 0,
            max: usize::MAX,
        }),
        &[Instruction::DamageDivided {
            total: AmountValue::ChosenX,
            remember_creatures: false,
        }],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
