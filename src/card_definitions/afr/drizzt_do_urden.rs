pub(in crate::cards) const RULES: CardRules = CardRules {
    keywords: Keywords::DOUBLE_STRIKE,
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::create_tokens(Card::from_catalogue_id(8688), 1)]),
        TriggeredAbility::untargeted(
            TriggerCondition::CreatureDiesWithPowerGreaterThanSource,
            &[Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::PlusOne,
                amount: AmountValue::DeathPowerAboveSource,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
