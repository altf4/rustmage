pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Creature,
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::modal(&[
            SpellMode {
                text: "Create a Gnome.",
                targets: TargetPlan::NONE,
                program: &[Instruction::create_tokens(Card(5267), 1)],
            },
            SpellMode {
                text: "Copy an artifact token you control.",
                targets: one(TargetRule::Filtered {
                    base: &TargetRule::your_permanent(ARTIFACT_KIND),
                    predicate: &TargetPredicate::Token,
                }),
                program: &[Instruction::CreateCopyToken {
                    subject: Subject::Targets,
                    amount: 1,
                }],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
