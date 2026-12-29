pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfAttacksOrBlocks,
        &[Instruction::ExileTopLibrary {
            players: PlayerSet::Opponent,
            amount: AmountValue::Fixed(2),
            result: LibraryExile::Only,
        }],
    )],
    deck_limit: None,
    ..CardRules::EMPTY
};
