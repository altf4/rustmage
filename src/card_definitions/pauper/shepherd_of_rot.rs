pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::tap(&[Instruction::LoseLife(
        PlayerSet::Each,
        AmountValue::Stat(StatValue::Count(CountFilter {
            subtype: Some("Zombie"),
            ..CountFilter::battlefield(CastRelation::Any, 0)
        })),
    )])],
    ..CardRules::EMPTY
};
