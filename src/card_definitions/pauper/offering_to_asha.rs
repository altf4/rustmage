pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SPELL),
        &[
            Instruction::CounterUnlessPay {
                cost: generic(4),
                subject: CounterSubject::Targets,
                exile: false,
                unpaid_skip: 0,
            },
            Instruction::gain_life(4),
        ],
    ),
    ..CardRules::EMPTY
};
