pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Enters {
            relation: CastRelation::Any,
            other: true,
            predicate: EntryPredicate::kinds(1),
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::BlinkSourceUntilEndStep],
    }],
    ..CardRules::EMPTY
};
