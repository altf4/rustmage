pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfBecomesTapped,
        &[Instruction::gain_life(1)],
    )],
    ..CardRules::EMPTY
};
