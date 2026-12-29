pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::ReturnToHand,
            Instruction::Draw(PlayerSet::TargetController, AmountValue::Fixed(1)),
        ],
    ),
    ..CardRules::EMPTY
};
