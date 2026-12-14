pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ExileSourceAndMatchingBattlefieldAndGraveyards {
                kinds: 1 | 64,
                maximum: AmountValue::Fixed(3),
            },
        ],
    ),
    ..CardRules::EMPTY
};
