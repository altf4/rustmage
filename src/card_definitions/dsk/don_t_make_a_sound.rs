pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SPELL),
        &[
            Instruction::CounterUnlessPay {
                amount: AmountValue::Fixed(2),
                subject: CounterSubject::Targets,
                exile: false,
                unpaid_skip: 1,
            },
            Instruction::surveil(2),
        ],
    ),
    ..CardRules::EMPTY
};
