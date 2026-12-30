pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::may(2),
        Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
        Instruction::Skip(1),
        Instruction::create_tokens(Card::from_catalogue_id(5487), 1),
    ])],
    ..CardRules::EMPTY
};
