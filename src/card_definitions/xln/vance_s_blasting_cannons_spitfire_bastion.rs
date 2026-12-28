pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::AtStep {
                step: TriggerStep::Upkeep,
                relation: CastRelation::You,
                guard: StepGuard::Always,
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ExileTopLibraryRemember {
                    players: PlayerSet::Controller,
                    amount: AmountValue::Fixed(1),
                },
                Instruction::IfExiledLibraryCard {
                    land: false,
                    skip: 1,
                },
                Instruction::GrantExiledResultCastThisTurn,
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Any,
                ordinal: Some(3),
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::May { skip: 1 }, Instruction::TransformSource],
        },
    ],
    ..CardRules::EMPTY
};
