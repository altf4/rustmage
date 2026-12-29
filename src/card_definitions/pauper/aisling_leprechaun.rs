pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfBlocksOrBecomesBlockedByCreature,
        &[Instruction::SetColors {
            subject: Subject::Entering,
            colors: ColorValue::Fixed(colors::GREEN),
            duration: AnimationDuration::Permanent,
        }],
    )],
    ..CardRules::EMPTY
};
