pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(2, TargetRule::in_your_graveyard(1 | 2 | 64)),
        &[
            Instruction::RETURN_TO_HAND,
            Instruction::GainLife(PlayerSet::Each, AmountValue::Fixed(4)),
            Instruction::ExileResolvingSpell,
        ],
    ),
    ..CardRules::EMPTY
};
