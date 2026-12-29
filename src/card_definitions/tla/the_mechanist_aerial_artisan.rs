// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Noncreature,
            ordinal: None,
        },
        &[Instruction::create_tokens(Card(5296), 1)],
    )],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(TargetRule::Filtered {
            base: &TargetRule::your_permanent(ARTIFACT_KIND),
            predicate: &TargetPredicate::Token,
        }),
        &[Instruction::animate(
            Subject::Targets,
            &AnimationSpec {
                artifact: true,
                creature_types: AnimationCreatureTypes::Named(&["Construct"]),
                base: Some((3, 1)),
                keywords: Keywords::FLYING,
                duration: AnimationDuration::EndOfTurn,
            },
        )],
    )],
    ..CardRules::EMPTY
};
