pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Spell),
        &[
            Instruction::CounterUnlessPay {
                cost: generic(1),
                subject: CounterSubject::Targets,
                exile: false,
                unpaid_skip: 0,
            },
            Instruction::Scry(1),
        ],
    ),
    ..CardRules::EMPTY
};
