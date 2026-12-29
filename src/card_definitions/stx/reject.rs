pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::spell(1 | PLANESWALKER_KIND)),
        &[Instruction::CounterUnlessPay {
            amount: AmountValue::Fixed(3),
            subject: CounterSubject::Targets,
            exile: true,
            unpaid_skip: 0,
        }],
    ),
    ..CardRules::EMPTY
};
