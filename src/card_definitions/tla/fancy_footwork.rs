pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::between(1, 2, TargetRule::CREATURE),
        &[
            Instruction::Untap(Subject::Targets),
            Instruction::grow(Subject::Targets, 2, 2),
        ],
    ),
    ..CardRules::EMPTY
};
