pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ExileSourceAndMatchingBattlefieldAndGraveyards {
                kinds: CREATURE_KIND | PLANESWALKER_KIND,
                maximum: AmountValue::Fixed(3),
            },
        ],
    ),
    ..CardRules::EMPTY
};
