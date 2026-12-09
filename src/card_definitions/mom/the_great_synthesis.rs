pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::DrawScaled(
                    PlayerSet::Controller,
                    AmountValue::Stat(StatValue::ControllerHandSize),
                ),
                Instruction::NoMaximumHandSizeWhileSourceControlled,
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::NONE,
            program: &[Instruction::ReturnCreaturesWithoutSubtype("Phyrexian")],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::CastAnyNumberFromHandFree,
                Instruction::ExileBattlefieldSourceReturn {
                    transformed: false,
                    under_owner: true,
                },
            ],
        },
    ],
    ..CardRules::EMPTY
};
