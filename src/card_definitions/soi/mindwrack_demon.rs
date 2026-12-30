pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    keywords: Keywords::FLYING.union(Keywords::TRAMPLE),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::mill(PlayerSet::Controller, 4)]),
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_UPKEEP,
            &[
                Instruction::If {
                    guard: StepGuard::at_most(StatValue::CONTROLLER_GRAVEYARD_CARD_TYPES, 3),
                    skip: 1,
                },
                Instruction::lose_life(4),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
