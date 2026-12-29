pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SPELL),
        &[Instruction::CounterUnlessPay {
            amount: AmountValue::Stat(StatValue::GraveyardCards),
            subject: CounterSubject::Targets,
            exile: false,
            unpaid_skip: 0,
        }],
    ),
    ..CardRules::EMPTY
};
