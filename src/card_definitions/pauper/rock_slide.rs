pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(
            usize::MAX,
            TargetRule::Filtered {
                base: &TargetRule::Filtered {
                    base: &TargetRule::CREATURE,
                    predicate: &TargetPredicate::AttackingOrBlocking,
                },
                predicate: &TargetPredicate::WithoutKeyword(Keywords::FLYING),
            },
        ),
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
