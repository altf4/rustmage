const PROWESS: TriggeredAbility = TriggeredAbility {
    condition: TriggerCondition::SpellCast {
        relation: CastRelation::You,
        filter: CastFilter::Noncreature,
        ordinal: None,
    },
    targets: TargetPlan::NONE,
    program: &[Instruction::grow(Subject::Source, 1, 1)],
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[
        PROWESS,
        TriggeredAbility {
            condition: TriggerCondition::Ward,
            targets: TargetPlan::NONE,
            program: &[Instruction::CounterRelatedUnlessPayLife(2)],
        },
    ],
    ..CardRules::EMPTY
};
