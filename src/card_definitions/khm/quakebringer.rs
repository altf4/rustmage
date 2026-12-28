pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OpponentsCantGainLife],
    }],
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::AtStep {
                step: TriggerStep::Upkeep,
                relation: CastRelation::You,
                guard: StepGuard::Always,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::damage_players(PlayerSet::Opponent, 2)],
        },
        TriggeredAbility {
            condition: TriggerCondition::InZone {
                zone: TargetZone::Graveyard,
                event: &TriggerCondition::When {
                    guard: StepGuard::ControlsPermanentSubtypeAny(&["Giant"]),
                    event: &TriggerCondition::AtStep {
                        step: TriggerStep::Upkeep,
                        relation: CastRelation::You,
                        guard: StepGuard::Always,
                    },
                },
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::damage_players(PlayerSet::Opponent, 2)],
        },
    ],
    extras: &CardExtras {
        foretell_cost: Some(ManaCost {
            generic: 2,
            colored: [0, 0, 0, 2, 0, 0],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
