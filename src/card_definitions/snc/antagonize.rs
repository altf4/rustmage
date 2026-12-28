// Typed implementation from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::grow(Subject::Targets, 4, 3)],
    ),
    ..CardRules::EMPTY
};
