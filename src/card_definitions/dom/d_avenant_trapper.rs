pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Historic,
            ordinal: None,
        },
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[Instruction::Tap(Subject::Targets)],
    }],
    ..CardRules::EMPTY
};
