pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::between(1, 3, TargetRule::Any),
        &[Instruction::DamageDivided {
            total: AmountValue::Fixed(3),
            remember_creatures: false,
        }],
    ),
    extras: &CardExtras {
        uncounterable: true,
        ..CardExtras::EMPTY
    },

    ..CardRules::EMPTY
};
