pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfBecomesBlocked,
            targets: TargetPlan::NONE,
            program: &[Instruction::LoseLife(
                PlayerSet::EventPlayer,
                AmountValue::Fixed(2),
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Noncreature,
                ordinal: None,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::grow(Subject::Source, 1, 1)],
        },
    ],
    ..CardRules::EMPTY
};
