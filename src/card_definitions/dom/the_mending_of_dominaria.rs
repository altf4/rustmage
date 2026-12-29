pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::mill(PlayerSet::Controller, 2),
                Instruction::may_return_from_graveyard(CREATURE_KIND),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::mill(PlayerSet::Controller, 2),
                Instruction::may_return_from_graveyard(CREATURE_KIND),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ReturnOwnedGraveyardPermanentsOfKinds(LAND_KIND),
                Instruction::ShuffleGraveyardIntoLibrary(PlayerSet::Controller),
            ],
        },
    ],
    ..CardRules::EMPTY
};
