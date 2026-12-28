pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::HASTE.union(Keywords::NO_POWER_LE_TWO_BLOCKERS),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::LandEntersYou,
        targets: TargetPlan::NONE,
        program: &[Instruction::grow(Subject::Source, 2, 2)],
    }],
    ..CardRules::EMPTY
};
