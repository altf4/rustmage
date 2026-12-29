pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::VIGILANCE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::EnlistBonus,
        &[Instruction::ResolveEnlistBonus],
    )],
    ..CardRules::EMPTY
};
