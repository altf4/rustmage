pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(2, TargetRule::CREATURE),
        &[
            Instruction::Tap,
            Instruction::PreventNextControllerUntap(Subject::Targets),
            Instruction::scry(1),
        ],
    ),
    ..CardRules::EMPTY
};
