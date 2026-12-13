pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: true,
        }),
        &[Instruction::Draw(PlayerSet::Each, 3)],
    ),
    ..CardRules::EMPTY
};
