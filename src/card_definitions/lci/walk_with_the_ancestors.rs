pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(1, TargetRule::in_your_graveyard(1 | 2 | 16 | 32 | 64 | 128)),
        &[
            Instruction::ReturnToHand,
            Instruction::Discover(AmountValue::Fixed(4)),
        ],
    ),
    ..CardRules::EMPTY
};
