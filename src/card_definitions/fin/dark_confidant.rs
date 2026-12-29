pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[Instruction::RevealTopToHandLoseManaValue(
            PlayerSet::Controller,
        )],
    )],
    ..CardRules::EMPTY
};
