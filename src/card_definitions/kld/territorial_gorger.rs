pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::PlayerCountersReceived(PlayerCounterKind::Energy),
        &[Instruction::grow(Subject::Source, 2, 2)],
    )],
    ..CardRules::EMPTY
};
