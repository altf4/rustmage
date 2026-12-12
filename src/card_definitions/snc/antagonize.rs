// Typed implementation from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::Grow {
            subject: Subject::Targets,
            power: 4,
            toughness: 3,
        }],
    ),
    ..CardRules::EMPTY
};
