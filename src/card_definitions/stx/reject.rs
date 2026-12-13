pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SpellKinds {
            kinds: 65,
            excluded: 0,
        }),
        &[Instruction::CounterUnlessPay {
            cost: ManaCost {
                generic: 3,
                colored: [0; 6],
            },
            subject: CounterSubject::Targets,
            exile: true,
            unpaid_skip: 0,
        }],
    ),
    ..CardRules::EMPTY
};
