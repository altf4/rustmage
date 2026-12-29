pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfAttacksWhileSaddled,
        &[Instruction::Grow {
            subject: Subject::Source,
            amount: AmountValue::Stat(StatValue::Count(CountFilter {
                subtype: Some("Mount"),
                ..CountFilter::controlled(0)
            })),
            power: 1,
            toughness: 1,
        }],
    )],
    activated: &[ActivatedAbility::saddle::<3>()],
    keywords: Keywords::FLYING.union(Keywords::LIFELINK),
    ..CardRules::EMPTY
};
