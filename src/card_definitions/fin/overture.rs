pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[Instruction::Mill(
            PlayerSet::Targeted,
            MillAmount::HalfLibraryRoundedDown,
        )],
    ),
    ..CardRules::EMPTY
};
