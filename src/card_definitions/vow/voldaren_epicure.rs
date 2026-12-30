pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::damage_players(PlayerSet::Opponent, 1),
        Instruction::create_tokens(Card::from_catalogue_id(5346), 1),
    ])],
    ..CardRules::EMPTY
};
