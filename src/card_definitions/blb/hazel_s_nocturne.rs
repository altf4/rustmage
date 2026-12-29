pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(2, TargetRule::in_your_graveyard(CREATURE_KIND)),
        &[
            Instruction::RETURN_TO_HAND,
            Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(2)),
            Instruction::gain_life(2),
        ],
    ),
    ..CardRules::EMPTY
};
