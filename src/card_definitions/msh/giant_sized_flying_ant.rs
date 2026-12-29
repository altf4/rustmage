pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility::enters(&[Instruction::modal(&[
        SpellMode {
            text: "Tap target nonland permanent.",
            targets: one(TargetRule::NONLAND_PERMANENT),
            program: &[Instruction::Tap(Subject::Targets)],
        },
        SpellMode {
            text: "Untap target nonland permanent.",
            targets: one(TargetRule::NONLAND_PERMANENT),
            program: &[Instruction::Untap(Subject::Targets)],
        },
    ])])],
    keywords: Keywords::FLYING.union(Keywords::FLASH),
    ..CardRules::EMPTY
};
