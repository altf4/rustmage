// Directly authored from the complete pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::creature_you_control())),
        &[
            Instruction::grow(Subject::Targets, 1, 1),
            Instruction::draw(1),
            Instruction::gain_life(1),
        ],
    ),
    ..CardRules::EMPTY
};
