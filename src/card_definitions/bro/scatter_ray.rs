pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::spell(1 | 16)),
        &[Instruction::CounterUnlessPay {
            cost: ManaCost {
                generic: 4,
                colored: [0, 0, 0, 0, 0, 0],
            },
            subject: CounterSubject::Targets,
            exile: false,
            unpaid_skip: 0,
        }],
    ),

    ..CardRules::EMPTY
};
