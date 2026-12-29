pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::VIGILANCE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::OtherCreatureEntersYouIfGreaterStats,
        &[
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
            Instruction::create_tokens(Card(5296), 1),
        ],
    )],
    ..CardRules::EMPTY
};
