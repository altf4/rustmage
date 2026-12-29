pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility::OFFSPRING_COPY,
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_UPKEEP,
            &[Instruction::RevealTopToHandLoseManaValue(
                PlayerSet::Controller,
            )],
        ),
    ],
    extras: &CardExtras {
        offspring_cost: Some(ManaCost::BLACK),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
