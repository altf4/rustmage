pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Spell),
        &[
            Instruction::IfTargetControllerPoisonAtLeast {
                minimum: 3,
                skip: 2,
            },
            Instruction::Counter,
            Instruction::Skip(1),
            Instruction::CounterUnlessPay {
                cost: generic(2),
                subject: CounterSubject::Targets,
                exile: false,
                unpaid_skip: 0,
            },
        ],
    ),
    ..CardRules::EMPTY
};
