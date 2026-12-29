pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::spell(CREATURE_KIND | ARTIFACT_KIND)),
        &[Instruction::counter_unless_pay::<4>(
            CounterSubject::Targets,
        )],
    ),

    ..CardRules::EMPTY
};
