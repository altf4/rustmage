pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::BattlefieldDeparture(DepartureRule {
                subject: DepartureSubject::SelfOrOtherMatching,
                ..DepartureRule::YOUR_CREATURE_DIES
            }),
            &[Instruction::gain_life(1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::at_least(StatValue::LifeGainedThisTurn, 3),
                event: &TriggerCondition::YOUR_END_STEP,
            },
            &[Instruction::TransformSource],
        ),
    ],
    ..CardRules::EMPTY
};
