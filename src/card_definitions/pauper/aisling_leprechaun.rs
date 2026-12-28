pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfBlocksOrBecomesBlockedByCreature,
        targets: TargetPlan::NONE,
        program: &[Instruction::SetColors {
            subject: Subject::Entering,
            colors: ColorValue::Fixed(16),
            duration: AnimationDuration::Permanent,
        }],
    }],
    ..CardRules::EMPTY
};
