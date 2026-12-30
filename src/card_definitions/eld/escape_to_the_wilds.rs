pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::exile_and_play_through_next_turn(5),
            Instruction::AdditionalLandPlays(AmountValue::Fixed(1)),
        ],
    ),
    ..CardRules::EMPTY
};
