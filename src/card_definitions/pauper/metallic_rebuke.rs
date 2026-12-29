pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SPELL),
        &[Instruction::CounterUnlessPay {
            cost: generic(3),
            subject: CounterSubject::Targets,
            exile: false,
            unpaid_skip: 0,
        }],
    ),
    extras: &CardExtras {
        has_improvise: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
