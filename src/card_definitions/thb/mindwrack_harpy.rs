pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        &[Instruction::mill(PlayerSet::Each, 3)],
    )],
    ..CardRules::EMPTY
};
