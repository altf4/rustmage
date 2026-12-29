pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::in_your_graveyard(PERMANENT_KINDS)),
        &[
            Instruction::ReturnToHand,
            Instruction::Proliferate(AmountValue::Fixed(1)),
        ],
    ),
    ..CardRules::EMPTY
};
