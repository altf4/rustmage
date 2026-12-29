pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::EnlistBonus,
        &[Instruction::ResolveEnlistBonus],
    )],
    ..CardRules::EMPTY
};
