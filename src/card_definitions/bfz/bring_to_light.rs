pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::SearchKindsAtMostManaValue {
                kinds: CREATURE_KIND | INSTANT_OR_SORCERY,
                maximum: AmountValue::ColorsSpent,
                destination: SearchDestination::ExileAndRemember,
                reveal: false,
            },
            Instruction::CastRememberedExileFree,
        ],
    ),
    ..CardRules::EMPTY
};
