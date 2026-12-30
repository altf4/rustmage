// Directly authored from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility::enters(&[Instruction::modal(&[
        SpellMode::untargeted(
            "Gain haste this turn",
            &[Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::HASTE,
            }],
        ),
        SpellMode {
            text: "Destroy an artifact or enchantment",
            targets: one(TargetRule::ARTIFACT_OR_ENCHANTMENT),
            program: &[Instruction::DESTROY],
        },
    ])])],
    ..CardRules::EMPTY
};
