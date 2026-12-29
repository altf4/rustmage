pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::ExileGraveyard(PlayerSet::Opponent),
        Instruction::create_tokens(Card(5238), 1),
    ])],
    ..CardRules::EMPTY
};
