pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(1, TargetRule::in_your_graveyard(PERMANENT_KINDS)),
        &[
            Instruction::RETURN_TO_HAND,
            Instruction::Discover(AmountValue::Fixed(4)),
        ],
    ),
    ..CardRules::EMPTY
};
