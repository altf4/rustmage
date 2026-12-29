pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::dies(&[
        Instruction::damage_players(PlayerSet::Controller, 1),
        Instruction::create_tokens(Card(5296), 1),
    ])],
    keywords: Keywords::MENACE,
    ..CardRules::EMPTY
};
