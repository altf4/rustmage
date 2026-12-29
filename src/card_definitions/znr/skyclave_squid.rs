pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::DEFENDER,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::LANDFALL,
        targets: TargetPlan::NONE,
        program: &[Instruction::AttackWithoutDefenderThisTurn],
    }],
    ..CardRules::EMPTY
};
