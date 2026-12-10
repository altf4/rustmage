pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::VIGILANCE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::EnlistBonus,
        targets: TargetPlan::NONE,
        program: &[Instruction::ResolveEnlistBonus],
    }],
    ..CardRules::EMPTY
};
