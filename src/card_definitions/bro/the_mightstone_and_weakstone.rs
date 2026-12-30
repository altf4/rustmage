pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[Instruction::modal(&[
        SpellMode::untargeted("Draw two cards", &[Instruction::draw(2)]),
        SpellMode {
            text: "Give a creature -5/-5",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::grow(Subject::Targets, -5, -5)],
        },
    ])])],
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::Tagged {
            production: &ManaProduction::colorless(2),
            quality: &ManaQuality::restricted(ManaRestriction::ExceptNonArtifactSpells),
        },
    )])],
    ..CardRules::EMPTY
};
