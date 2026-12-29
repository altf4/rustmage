// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(2, TargetRule::CREATURE),
        &[
            Instruction::Untap(Subject::Targets),
            Instruction::grow(Subject::Targets, 2, 2),
        ],
    ),
    ..CardRules::EMPTY
};
