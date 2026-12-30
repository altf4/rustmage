pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::ChoiceStat {
            colors: colors::GREEN,
            amount: &StatValue::Count(CountFilter {
                subtype: Some("Elf"),
                ..CountFilter::battlefield(CastRelation::Any, 0)
            }),
        },
    )])],
    ..CardRules::EMPTY
};
