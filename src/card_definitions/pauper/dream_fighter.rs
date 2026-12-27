pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfBlocksOrBecomesBlockedByCreature,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::PhaseOut(Subject::Source),
            Instruction::PhaseOut(Subject::Entering),
        ],
    }],
    ..CardRules::EMPTY
};
