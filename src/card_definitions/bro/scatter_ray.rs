pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::spell(CREATURE_KIND | ARTIFACT_KIND)),
        &[Instruction::counter_unless_pay(CounterSubject::Targets, 4)],
    ),

    ..CardRules::EMPTY
};
