pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 1 },
            &[
                Instruction::Draw(
                    PlayerSet::Controller,
                    AmountValue::Stat(StatValue::ControllerHandSize),
                ),
                Instruction::NoMaximumHandSizeWhileSourceControlled,
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 2 },
            &[Instruction::ReturnCreaturesWithoutSubtype("Phyrexian")],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 3 },
            &[
                Instruction::CastAnyNumberFromHandFree,
                Instruction::ExileBattlefieldSourceReturn {
                    transformed: false,
                    under_owner: true,
                },
            ],
        ),
    ],
    ..CardRules::EMPTY
};
