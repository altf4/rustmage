pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::CreatureDies {
                relation: CastRelation::You,
                other: false,
                nontoken: false,
                subtype: None,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::ChooseObjects {
                kind: EffectChoiceKind::ExileControlledLinked,
                players: PlayerSet::Opponent,
                filter: SacrificeFilter::CREATURE,
                amount: AmountValue::Fixed(1),
                optional_skip: None,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::AtStep {
                step: TriggerStep::End,
                relation: CastRelation::You,
                guard: StepGuard::AnyPlayerControlsNoCreatures,
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::SacrificeSource,
                Instruction::ChooseLinkedCreatureReturnWithCounters(2),
            ],
        },
    ],
    ..CardRules::EMPTY
};
