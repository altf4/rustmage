pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Enchantment,
            ordinal: None,
        },
        targets: one(TargetRule::CREATURE),
        program: &[Instruction::put_counters(
            Subject::Targets,
            CounterKind::PlusOne,
            1,
        )],
    }],
    ..CardRules::EMPTY
};
