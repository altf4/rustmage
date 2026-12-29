pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::create_tokens(Card(5323), 1),
        Instruction::CreateRolesMatching {
            token: Card(5248),
            filter: CreatureFilter::YOURS.with_subtype("Rat"),
        },
    ])],
    ..CardRules::EMPTY
};
