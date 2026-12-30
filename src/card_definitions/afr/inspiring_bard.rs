pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::enters(&[Instruction::modal(&[
        SpellMode {
            text: "Bardic Inspiration",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::grow(Subject::Targets, 2, 2)],
        },
        SpellMode::untargeted("Song of Rest", &[Instruction::gain_life(3)]),
    ])])],

    ..CardRules::EMPTY
};
