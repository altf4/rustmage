pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::attacks(&[
        Instruction::discard(1),
        Instruction::Draw(
            PlayerSet::Controller,
            AmountValue::Stat(StatValue::CardsDiscardedThisTurn),
        ),
    ])],
    keywords: Keywords::FLYING.union(Keywords::DEATHTOUCH),
    ..CardRules::EMPTY
};
