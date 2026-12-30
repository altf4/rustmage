pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::tap(&[Instruction::GainLife(
        PlayerSet::Controller,
        AmountValue::Stat(StatValue::Count(CountFilter {
            subtype: Some("Elf"),
            ..CountFilter::battlefield(CastRelation::Any, 0)
        })),
    )])],
    ..CardRules::EMPTY
};
