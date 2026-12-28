pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::ControlledPermanentKeywords {
                kinds: 1,
                other: false,
                keywords: Keywords::HASTE,
            },
            StaticAbilityFragment::ControlledCreatureKindBonus {
                other: false,
                kinds: 1,
                stats: Stats {
                    power: 1,
                    toughness: 0,
                },
            },
        ],
    }],
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::AtStep {
                step: TriggerStep::End,
                relation: CastRelation::You,
                guard: StepGuard::Always,
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::ExileControlledPermanentsRemember,
                    players: PlayerSet::Controller,
                    filter: SacrificeFilter {
                        tokens: Some(false),
                        ..SacrificeFilter::ARTIFACT_OR_CREATURE
                    },
                    amount: AmountValue::Fixed(0),
                    optional_skip: None,
                },
                Instruction::ScheduleStepWithExiledResult {
                    step: TriggerStep::Upkeep,
                    relation: CastRelation::You,
                    ability: 1,
                },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::NONE,
            program: &[Instruction::ReturnDelayedExiledPermanentsToOwners],
        },
    ],
    ..CardRules::EMPTY
};
