pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::RememberOpposingPermanentsWithoutKinds(32),
                    players: PlayerSet::Controller,
                    filter: SacrificeFilter::ANY,
                    amount: AmountValue::Fixed(4),
                    optional_skip: None,
                },
                Instruction::PutRememberedPermanentCounters {
                    kind: CounterKind::Aim,
                    amount: AmountValue::Fixed(1),
                },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::InterveningIf {
                guard: StepGuard::Expression {
                    value: StatValue::OpposingPermanentsWithCounter(CounterKind::Aim),
                    minimum: Some(2),
                    maximum: None,
                },
                event: &TriggerCondition::YOUR_END_STEP,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::DestroyRandomOpposingPermanentWithCounter(
                CounterKind::Aim,
            )],
        },
    ],
    ..CardRules::EMPTY
};
