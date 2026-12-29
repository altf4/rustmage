pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::spell(4 | 8)),
        &[
            Instruction::CounterUnlessPay {
                cost: generic(1),
                subject: CounterSubject::Targets,
                exile: false,
                unpaid_skip: 0,
            },
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
