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
                    filter: SacrificeFilter {
                        keywords: Keywords::NONE,
                        source_only: false,
                        kinds: 0,
                        nonland: false,
                        other: false,
                        tokens: None,
                        artifact_enchantment_or_token: false,
                        subtype: None,
                    },
                    amount: 4,
                    optional_skip: None,
                },
                Instruction::PutRememberedPermanentCounters {
                    kind: CounterKind::Aim,
                    amount: 1,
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
