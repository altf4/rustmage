pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::LandEntersYou,
        targets: TargetPlan::NONE,
        program: &[Instruction::grow(Subject::Source, 2, 2)],
    }],
    keywords: Keywords::FIRST_STRIKE,
    ..CardRules::EMPTY
};
