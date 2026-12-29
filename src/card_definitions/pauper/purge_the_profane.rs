pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[
            Instruction::discard_from(PlayerSet::Targeted, AmountValue::Fixed(2)),
            Instruction::gain_life(2),
        ],
    ),
    ..CardRules::EMPTY
};
