pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::HASTE,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::may(2),
        Instruction::PutCounters {
            subject: Subject::Source,
            kind: CounterKind::PlusOne,
            amount: AmountValue::Fixed(1),
        },
        Instruction::Skip(1),
        Instruction::create_tokens(Card::from_catalogue_id(5487), 1),
    ])],
    ..CardRules::EMPTY
};
