pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::affect_group(
                BattlefieldGroup::CREATURES_OR_PLANESWALKERS,
                BattlefieldGroupEffect::Destroy,
            ),
            Instruction::If {
                guard: StepGuard::YourTurn,
                skip: 1,
            },
            Instruction::scry(2),
        ],
    ),
    ..CardRules::EMPTY
};
