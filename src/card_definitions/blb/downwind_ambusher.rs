pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    triggers: &[TriggeredAbility::enters(&[Instruction::modal(&[
        SpellMode {
            text: "Target creature an opponent controls gets -1/-1 until end of turn.",
            targets: one(TargetRule::OPPOSING_CREATURE),
            program: &[Instruction::grow(Subject::Targets, -1, -1)],
        },
        SpellMode {
            text: "Destroy target creature an opponent controls that was dealt damage this turn.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::OPPOSING_CREATURE,
                predicate: &TargetPredicate::Damaged,
            }),
            program: &[Instruction::DESTROY],
        },
    ])])],
    keywords: Keywords::FLASH,
    ..CardRules::EMPTY
};
