pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[
            Instruction::discard_from(PlayerSet::Targeted, AmountValue::Fixed(1)),
            Instruction::mill(PlayerSet::Targeted, 1),
        ],
    ),
    ..CardRules::EMPTY
};
