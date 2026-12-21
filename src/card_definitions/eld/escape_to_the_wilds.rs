pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ExileTopPlay {
                amount: 5,
                next_turn: true,
            },
            Instruction::AdditionalLandPlays(1),
        ],
    ),
    ..CardRules::EMPTY
};
