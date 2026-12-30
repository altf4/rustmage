pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::NO_POWER_LE_TWO_BLOCKERS,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::may(2),
        Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 2),
        Instruction::Skip(1),
        Instruction::create_tokens(Card::from_catalogue_id(5487), 2),
    ])],
    ..CardRules::EMPTY
};
