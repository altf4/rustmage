pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING.union(Keywords::TRAMPLE),
    triggers: &[TriggeredAbility::dies(&[Instruction::modal(&[
        SpellMode::untargeted(
            "Exile and play two cards",
            &[Instruction::exile_and_play_through_next_turn(2)],
        ),
        SpellMode::untargeted(
            "Create three Treasure tokens",
            &[Instruction::create_tokens(Card::from_catalogue_id(5302), 3)],
        ),
    ])])],
    ..CardRules::EMPTY
};
