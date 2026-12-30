pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::attacks(&[Instruction::Grow {
        subject: Subject::Source,
        amount: AmountValue::Stat(StatValue::Count(CountFilter {
            subtype: Some("Cleric"),
            ..CountFilter::battlefield(CastRelation::Any, 0)
        })),
        power: 1,
        toughness: 1,
    }])],
    ..CardRules::EMPTY
};
