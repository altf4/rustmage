pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 3),
    keywords: Keywords::HASTE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfCast,
        &[Instruction::Cascade],
    )],
    ..CardRules::EMPTY
};
