pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::ManaValueAtMost {
            base: &TargetRule::spell(CREATURE_KIND),
            amount: AmountValue::Fixed(4),
            maximum: Some(4),
        }),
        &[Instruction::CounterExile],
    ),
    extras: &CardExtras {
        devoid: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
