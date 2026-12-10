pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::EnlistBonus,
        targets: TargetPlan::NONE,
        program: &[Instruction::ResolveEnlistBonus],
    }],
    ..CardRules::EMPTY
};
