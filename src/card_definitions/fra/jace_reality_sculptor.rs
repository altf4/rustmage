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
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(1),
                &[
                    Instruction::EnsureJaceToken,
                    Instruction::EmpowerJace(AmountValue::Stat(StatValue::Count(CountFilter {
                        subtype: Some("Island"),
                        ..CountFilter::controlled(0)
                    }))),
                ],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(-3),
                &[Instruction::ScheduleOpponentAttackUntilNextTurn { ability: 0 }],
            )
        },
        ActivatedAbility {
            guard: ActivationGuard::ControlledPlaneswalkerSubtypeLoyaltyAtLeast {
                subtype: "Jace",
                minimum: 25,
            },
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(0),
                &[Instruction::ExileOpponentLibrariesExceptBottom],
            )
        },
    ],
    ..CardRules::EMPTY
};
