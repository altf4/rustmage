pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility::enters(&[Instruction::modal(&[
        SpellMode {
            text: "Tap target creature.",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::Tap(Subject::Targets)],
        },
        SpellMode {
            text: "Untap target creature.",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::Untap(Subject::Targets)],
        },
        SpellMode::untargeted(
            "Draw a card, then discard a card.",
            &[Instruction::draw(1), Instruction::discard(1)],
        ),
    ])])],
    keywords: Keywords::FLASH,
    ..CardRules::EMPTY
};
