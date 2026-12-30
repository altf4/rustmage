pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::VIGILANCE,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Eerie,
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::Possession,
                1,
            )],
        ),
        TriggeredAbility::dies(&[Instruction::CreateSizedToken {
            token: Card::from_catalogue_id(5675),
            size: AmountValue::SourceTotalCounters,
        }]),
    ],
    ..CardRules::EMPTY
};
