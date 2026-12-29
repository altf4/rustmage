pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::NONLAND_PERMANENT),
        &[
            Instruction::ReturnToHand,
            Instruction::Mill(PlayerSet::Each, MillAmount::Fixed(2)),
        ],
    ),
    ..CardRules::EMPTY
};
