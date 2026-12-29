pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SPELL),
        &[
            Instruction::IfTargetControllerPoisonAtLeast {
                minimum: 3,
                skip: 2,
            },
            Instruction::Counter,
            Instruction::Skip(1),
            Instruction::counter_unless_pay::<2>(CounterSubject::Targets),
        ],
    ),
    ..CardRules::EMPTY
};
