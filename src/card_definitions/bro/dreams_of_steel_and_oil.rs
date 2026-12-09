pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Player {
            opponent_only: true,
        })),
        &[Instruction::ExileFromRevealedHandAndGraveyard { kinds: 1 | 16 }],
    ),
    ..CardRules::EMPTY
};
