pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::may(2),
        Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
        Instruction::Skip(1),
        Instruction::create_tokens(Card::from_catalogue_id(5487), 1),
    ])],
    ..CardRules::EMPTY
};
