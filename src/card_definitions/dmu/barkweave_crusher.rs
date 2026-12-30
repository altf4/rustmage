pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 5),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::EnlistBonus,
        &[Instruction::ResolveEnlistBonus],
    )],
    ..CardRules::EMPTY
};
