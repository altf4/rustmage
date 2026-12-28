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
            condition: TriggerCondition::AtStep {
                step: TriggerStep::End,
                relation: CastRelation::You,
                guard: StepGuard::Expression {
                    value: StatValue::OpposingPermanentsWithCounter(CounterKind::Aim),
                    minimum: Some(2),
                    maximum: None,
                },
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::DestroyRandomOpposingPermanentWithCounter(
                CounterKind::Aim,
            )],
        },
    ],
    ..CardRules::EMPTY
};
