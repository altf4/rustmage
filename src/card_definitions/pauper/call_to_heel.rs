pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::ReturnToHand,
            Instruction::Draw(PlayerSet::TargetController, AmountValue::Fixed(1)),
        ],
    ),
    ..CardRules::EMPTY
};
