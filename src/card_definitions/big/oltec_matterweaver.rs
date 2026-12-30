pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Creature,
            ordinal: None,
        },
        &[Instruction::modal(&[
            SpellMode::untargeted(
                "Create a Gnome.",
                &[Instruction::create_tokens(Card(5267), 1)],
            ),
            SpellMode {
                text: "Copy an artifact token you control.",
                targets: one(TargetRule::Filtered {
                    base: &TargetRule::your_permanent(ARTIFACT_KIND),
                    predicate: &TargetPredicate::Token,
                }),
                program: &[Instruction::copy_tokens(Subject::Targets, 1)],
            },
        ])],
    )],
    ..CardRules::EMPTY
};
