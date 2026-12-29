// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_CREATURE_ENTERS,
            &[Instruction::gain_life(1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                event: &TriggerCondition::YOUR_END_STEP,
                guard: StepGuard::UnsolvedLifeGainedAtLeast(5),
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
            &[Instruction::GrantCreatureGraveyardCast],
        )
    }],
    ..CardRules::EMPTY
};
