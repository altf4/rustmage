// The temporary land form keeps abilities and ends at this controller's next turn.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::InterveningIf {
                guard: StepGuard::SourceCreature,
                event: &TriggerCondition::SpellCast {
                    relation: CastRelation::You,
                    filter: CastFilter::Colors {
                        filter: &CastFilter::Any,
                        mask: 2,
                    },
                    ordinal: None,
                },
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::grow(Subject::Source, 1, 1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::YOUR_END_STEP,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::Untap(Subject::Source),
                Instruction::BecomeSourceLandUntilNextTurn,
            ],
        },
    ],
    ..CardRules::EMPTY
};
