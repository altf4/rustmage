pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::mill(PlayerSet::Controller, 10)]),
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_UPKEEP,
            &[Instruction::ReturnRandomGraveyardCardByType],
        ),
    ],
    ..CardRules::EMPTY
};
