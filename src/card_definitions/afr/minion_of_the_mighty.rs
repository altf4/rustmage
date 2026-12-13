pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 1),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacksWithTotalPowerAtLeast(6),
        targets: TargetPlan::NONE,
        program: &[Instruction::PutHandCreatureSubtypeAttacking("Dragon")],
    }],

    ..CardRules::EMPTY
};
