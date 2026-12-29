pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfBecomesBlocked,
        &[Instruction::UntapControlledLandsUpTo(3)],
    )],
    ..CardRules::EMPTY
};
