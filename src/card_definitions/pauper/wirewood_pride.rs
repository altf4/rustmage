pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::Grow {
            subject: Subject::Targets,
            power: 1,
            toughness: 1,
            amount: AmountValue::Stat(StatValue::Count(CountFilter {
                subtype: Some("Elf"),
                ..CountFilter::battlefield(CastRelation::Any, 0)
            })),
        }],
    ),
    ..CardRules::EMPTY
};
