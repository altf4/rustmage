// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Creature,
            min: 0,
            max: 2,
        }),
        &[
            Instruction::Untap,
            Instruction::Grow {
                subject: Subject::Targets,
                power: 2,
                toughness: 2,
            },
        ],
    ),
    ..CardRules::EMPTY
};
