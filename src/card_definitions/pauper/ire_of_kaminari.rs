pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[Instruction::Damage(AmountValue::Stat(StatValue::Count(
            CountFilter {
                subtype: Some("Arcane"),
                ..CountFilter::in_your_graveyard(0)
            },
        )))],
    ),
    ..CardRules::EMPTY
};
