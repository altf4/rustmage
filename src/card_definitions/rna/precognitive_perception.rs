pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::IfCastDuringYourMainPhase { skip: 1 },
            Instruction::scry(3),
            Instruction::draw(3),
        ],
    ),
    ..CardRules::EMPTY
};
