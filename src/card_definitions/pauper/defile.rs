pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::Grow {
            subject: Subject::Targets,
            power: -1,
            toughness: -1,
            amount: AmountValue::Stat(StatValue::Count(CountFilter {
                subtype: Some("Swamp"),
                ..CountFilter::controlled(LAND_KIND)
            })),
        }],
    ),
    ..CardRules::EMPTY
};
