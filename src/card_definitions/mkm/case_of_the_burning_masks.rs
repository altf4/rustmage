pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::OPPOSING_CREATURE),
            program: &[Instruction::damage(3)],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::SourceUnsolved(&StepGuard::at_least(
                    StatValue::DistinctControlledDamageSourcesThisTurn,
                    3,
                )),
                event: &TriggerCondition::YOUR_END_STEP,
            },
            &[Instruction::SolveSource],
        ),
    ],
    activated: &[ActivatedAbility {
        guard: ActivationGuard::SourceSolved,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            &[Instruction::ExileTopChoosePlay {
                amount: AmountValue::Fixed(3),
                next_turn: false,
            }],
        )
    }],
    ..CardRules::EMPTY
};
