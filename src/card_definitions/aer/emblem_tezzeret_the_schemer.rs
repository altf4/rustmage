pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Emblem,
    deck_limit: None,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        targets: one(TargetRule::your_permanent(ARTIFACT_KIND)),
        program: &[Instruction::animate(
            Subject::Targets,
            &AnimationSpec {
                artifact: true,
                creature_types: AnimationCreatureTypes::Unchanged,
                base: Some((5, 5)),
                keywords: Keywords::NONE,
                duration: AnimationDuration::Permanent,
            },
        )],
    }],
    ..CardRules::EMPTY
};
