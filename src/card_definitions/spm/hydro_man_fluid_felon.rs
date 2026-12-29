// The temporary land form keeps abilities and ends at this controller's next turn.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::SourceCreature,
                event: &TriggerCondition::SpellCast {
                    relation: CastRelation::You,
                    filter: CastFilter::Colors {
                        filter: &CastFilter::Any,
                        mask: colors::BLUE,
                    },
                    ordinal: None,
                },
            },
            &[Instruction::grow(Subject::Source, 1, 1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_END_STEP,
            &[
                Instruction::Untap(Subject::Source),
                Instruction::BecomeSourceLandUntilNextTurn,
            ],
        ),
    ],
    ..CardRules::EMPTY
};
