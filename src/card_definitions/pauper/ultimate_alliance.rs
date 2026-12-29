pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::Damage(AmountValue::Stat(StatValue::Count(
            CountFilter::controlled(1),
        )))],
    ),
    ..CardRules::EMPTY
};
