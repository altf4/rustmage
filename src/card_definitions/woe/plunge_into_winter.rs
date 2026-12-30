pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(1, TargetRule::CREATURE),
        &[
            Instruction::Tap(Subject::Targets),
            Instruction::scry(1),
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
