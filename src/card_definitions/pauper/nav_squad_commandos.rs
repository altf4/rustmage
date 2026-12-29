pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacksWithAtLeastOtherCreatures(2),
        targets: TargetPlan::NONE,
        program: &[
            Instruction::grow(Subject::Source, 1, 1),
            Instruction::Untap(Subject::Source),
        ],
    }],
    ..CardRules::EMPTY
};
