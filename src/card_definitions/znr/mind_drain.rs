pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[
            Instruction::discard_from(PlayerSet::Targeted, AmountValue::Fixed(2)),
            Instruction::mill(PlayerSet::Targeted, 1),
            Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(1)),
            Instruction::gain_life(1),
        ],
    ),
    ..CardRules::EMPTY
};
