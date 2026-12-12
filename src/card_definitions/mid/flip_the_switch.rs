pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Spell),
        &[
            Instruction::CounterUnlessPay {
                cost: ManaCost {
                    generic: 4,
                    colored: [0, 0, 0, 0, 0, 0],
                },
                subject: CounterSubject::Targets,
                exile: false,
                unpaid_skip: 0,
            },
            Instruction::CreateTokens {
                token: Card(8111),
                amount: 1,
                tapped: false,
            },
        ],
    ),
    ..CardRules::EMPTY
};
