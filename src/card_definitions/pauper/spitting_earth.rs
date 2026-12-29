pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::Damage(AmountValue::Stat(StatValue::Count(
            CountFilter {
                subtype: Some("Mountain"),
                ..CountFilter::controlled(LAND_KIND)
            },
        )))],
    ),
    ..CardRules::EMPTY
};
