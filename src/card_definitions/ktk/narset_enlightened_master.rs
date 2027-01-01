pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::FIRST_STRIKE.union(Keywords::HEXPROOF),
    triggers: &[TriggeredAbility::attacks(&[Instruction::ExileTopLibrary {
        players: PlayerSet::Controller,
        amount: AmountValue::Fixed(4),
        result: LibraryExile::CastNoncreatureFreeThisTurn,
    }])],
    ..CardRules::EMPTY
};
