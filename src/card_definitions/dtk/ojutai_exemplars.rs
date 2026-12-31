pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),

    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Noncreature,
            ordinal: None,
        },
        &[Instruction::modal(&[
            SpellMode {
                text: "Tap target creature",
                targets: one(TargetRule::CREATURE),
                program: &[Instruction::Tap(Subject::Targets)],
            },
            SpellMode::untargeted(
                "This creature gains first strike and lifelink until end of turn",
                &[Instruction::GrantKeywords {
                    subject: Subject::Source,
                    keywords: Keywords::FIRST_STRIKE.union(Keywords::LIFELINK),
                }],
            ),
            SpellMode::untargeted(
                "Exile this creature, then return it to the battlefield tapped under its owner's control",
                &[Instruction::ExileBattlefieldSourceReturnToOwner(
                    SourceReturnState::Tapped,
                )],
            ),
        ])],
    )],
    ..CardRules::EMPTY
};
