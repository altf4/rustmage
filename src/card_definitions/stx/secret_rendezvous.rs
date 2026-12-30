pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[Instruction::Draw(PlayerSet::Each, AmountValue::Fixed(3))],
    ),
    ..CardRules::EMPTY
};
