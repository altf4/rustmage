pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::Damage(AmountValue::Sum(&[
            AmountValue::Fixed(3),
            AmountValue::Stat(StatValue::Count(CountFilter::controlled(16))),
        ]))],
    ),
    ..CardRules::EMPTY
};
