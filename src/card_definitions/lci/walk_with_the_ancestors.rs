pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(
            1,
            TargetRule::in_your_graveyard(
                CREATURE_KIND
                    | LAND_KIND
                    | ARTIFACT_KIND
                    | ENCHANTMENT_KIND
                    | PLANESWALKER_KIND
                    | KINDRED_KIND,
            ),
        ),
        &[
            Instruction::RETURN_TO_HAND,
            Instruction::Discover(AmountValue::Fixed(4)),
        ],
    ),
    ..CardRules::EMPTY
};
