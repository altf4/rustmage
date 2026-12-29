pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 1),
    keywords: Keywords::HASTE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::EACH_END_STEP,
        targets: TargetPlan::NONE,
        program: &[Instruction::SacrificeSource],
    }],
    ..CardRules::EMPTY
};
