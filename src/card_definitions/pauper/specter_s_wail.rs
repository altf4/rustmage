pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[Instruction::DiscardRandom(PlayerSet::Targeted, 1)],
    ),
    ..CardRules::EMPTY
};
