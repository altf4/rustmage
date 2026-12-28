pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::draw(2),
            Instruction::IfCastDuringYourMainPhase { skip: 1 },
            Instruction::gain_life(2),
        ],
    ),
    ..CardRules::EMPTY
};
