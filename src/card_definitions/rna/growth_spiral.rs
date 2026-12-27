pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Draw(PlayerSet::Controller, 1),
            Instruction::MayPutHandLand {
                tapped: false,
                skip: 0,
            },
        ],
    ),
    ..CardRules::EMPTY
};
