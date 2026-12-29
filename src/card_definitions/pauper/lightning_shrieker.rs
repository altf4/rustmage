pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::FLYING
        .union(Keywords::TRAMPLE)
        .union(Keywords::HASTE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::EACH_END_STEP,
        targets: TargetPlan::NONE,
        program: &[Instruction::ShuffleSourceIntoOwnerLibrary],
    }],
    ..CardRules::EMPTY
};
