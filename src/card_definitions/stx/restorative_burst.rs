pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(
            2,
            TargetRule::in_your_graveyard(CREATURE_KIND | LAND_KIND | PLANESWALKER_KIND),
        ),
        &[
            Instruction::RETURN_TO_HAND,
            Instruction::GainLife(PlayerSet::Each, AmountValue::Fixed(4)),
            Instruction::ExileResolvingSpell,
        ],
    ),
    ..CardRules::EMPTY
};
