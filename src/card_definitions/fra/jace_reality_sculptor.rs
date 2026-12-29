// Pinned Oracle and XMage behavior; gated pending validation and review.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Granted(&TriggerCondition::Reflexive),
        &[Instruction::WeakenDeclaredAttacker(-5)],
    )],
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[
                Instruction::EnsureJaceToken,
                Instruction::EmpowerJace(AmountValue::Stat(StatValue::Count(CountFilter {
                    subtype: Some("Island"),
                    ..CountFilter::controlled(0)
                }))),
            ],
        ),
        ActivatedAbility::loyalty(
            -3,
            TargetPlan::NONE,
            &[Instruction::ScheduleOpponentAttackUntilNextTurn { ability: 0 }],
        ),
        ActivatedAbility {
            guard: ActivationGuard::ControlledPlaneswalkerSubtypeLoyaltyAtLeast {
                subtype: "Jace",
                minimum: 25,
            },
            ..ActivatedAbility::loyalty(
                0,
                TargetPlan::NONE,
                &[Instruction::ExileOpponentLibrariesExceptBottom],
            )
        },
    ],
    ..CardRules::EMPTY
};
