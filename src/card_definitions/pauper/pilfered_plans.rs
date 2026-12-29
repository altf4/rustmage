pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[
            Instruction::Mill(PlayerSet::Targeted, MillAmount::Fixed(2)),
            Instruction::draw(2),
        ],
    ),
    ..CardRules::EMPTY
};
