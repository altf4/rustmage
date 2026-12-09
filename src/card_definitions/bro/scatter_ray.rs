pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SpellKinds {
            kinds: 17,
            excluded: 0,
        }),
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
