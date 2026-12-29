pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[Instruction::Damage(AmountValue::Stat(StatValue::Count(
            CountFilter {
                subtype: Some("Mountain"),
                ..CountFilter::controlled(2)
            },
        )))],
    ),
    ..CardRules::EMPTY
};
