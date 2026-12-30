pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Spell {
            controller: CastRelation::Any,
            kinds: 0,
            excluded: CREATURE_KIND,
        }),
        &[Instruction::counter_unless_pay::<2>(
            CounterSubject::Targets,
        )],
    ),
    ..CardRules::EMPTY
};
