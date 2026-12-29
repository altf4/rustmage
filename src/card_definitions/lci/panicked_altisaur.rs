pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    activated: &[ActivatedAbility::tap(&[Instruction::damage_players(
        PlayerSet::Opponent,
        2,
    )])],
    keywords: Keywords::REACH,
    ..CardRules::EMPTY
};
