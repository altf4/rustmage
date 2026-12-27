pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::IfCastDuringYourMainPhase { skip: 1 },
            Instruction::Scry(3),
            Instruction::Draw(PlayerSet::Controller, 3),
        ],
    ),
    ..CardRules::EMPTY
};
