const ANOTHER_NONLAND: TargetPlan = one(TargetRule::Object(ObjectTarget {
    other: true,
    nonland: true,
    ..ObjectTarget::ANY
}));

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: ANOTHER_NONLAND,
            program: &[Instruction::PhaseOutTargetWhileSourceControlled],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: ANOTHER_NONLAND,
            program: &[Instruction::PhaseOutTargetWhileSourceControlled],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::DestroyCreaturesRememberControllers,
                Instruction::CreateTokensForDestroyedCreatures(Card::from_catalogue_id(6977)),
            ],
        },
    ],
    extras: &CardExtras {
        read_ahead: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
