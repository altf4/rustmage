pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Any,
            min: 1,
            max: 2,
        }),
        &[Instruction::DamageDivided {
            total: AmountValue::Fixed(2),
            remember_creatures: false,
        }],
    ),
    extras: &CardExtras {
        split_parent: Some(Card(16539)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
