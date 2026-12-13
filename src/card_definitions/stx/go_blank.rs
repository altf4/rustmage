pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: false,
        }),
        &[
            Instruction::Discard(PlayerSet::Targeted, 2),
            Instruction::ExileGraveyard(PlayerSet::Targeted),
        ],
    ),
    ..CardRules::EMPTY
};
