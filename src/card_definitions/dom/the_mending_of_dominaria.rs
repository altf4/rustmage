pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 1 },
            &[
                Instruction::mill(PlayerSet::Controller, 2),
                Instruction::may_return_from_graveyard(CREATURE_KIND),
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 2 },
            &[
                Instruction::mill(PlayerSet::Controller, 2),
                Instruction::may_return_from_graveyard(CREATURE_KIND),
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 3 },
            &[
                Instruction::ReturnOwnedGraveyardPermanentsOfKinds(LAND_KIND),
                Instruction::ShuffleGraveyardIntoLibrary(PlayerSet::Controller),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
