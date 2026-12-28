// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::grow(Subject::Targets, 5, 5),
            Instruction::RequireTargetsBlocked { group: 0 },
        ],
    ),
    ..CardRules::EMPTY
};
