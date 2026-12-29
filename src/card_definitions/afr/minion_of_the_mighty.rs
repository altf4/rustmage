pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 1),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfAttacksWithTotalPowerAtLeast(6),
        &[Instruction::PutHandCreatureSubtypeAttacking("Dragon")],
    )],

    ..CardRules::EMPTY
};
