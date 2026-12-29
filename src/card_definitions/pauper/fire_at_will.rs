pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::between(
            1,
            3,
            TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::AttackingOrBlocking,
            },
        ),
        &[Instruction::DamageDivided {
            total: AmountValue::Fixed(3),
            remember_creatures: false,
        }],
    ),
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(0, &[ChoiceColor::White, ChoiceColor::Red, ChoiceColor::Red]),
            ManaCost::with_symbols(
                0,
                &[ChoiceColor::White, ChoiceColor::White, ChoiceColor::Red],
            ),
            ManaCost::with_symbols(0, &[ChoiceColor::White; 3]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
