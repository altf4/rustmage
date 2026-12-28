pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: true,
        }),
        &[
            Instruction::ExileRevealedNonlandOrAnyGraveyardCard,
            Instruction::lose_life(1),
        ],
    ),
    ..CardRules::EMPTY
};
