// Directly authored from pinned Oracle and XMage sources; admission awaits rules tests.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::enters(&[Instruction::modal(&[
        SpellMode {
            text: "Destroy target noncreature, nonland permanent.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::NONLAND_PERMANENT,
                predicate: &TargetPredicate::WithoutKinds(CREATURE_KIND),
            }),
            program: &[Instruction::DESTROY],
        },
        SpellMode::untargeted("You gain 4 life.", &[Instruction::gain_life(4)]),
    ])])],
    ..CardRules::EMPTY
};
