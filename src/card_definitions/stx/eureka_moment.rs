pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Draw(PlayerSet::Controller, 2),
            Instruction::PutHandLand { tapped: false },
        ],
    ),
    ..CardRules::EMPTY
};
