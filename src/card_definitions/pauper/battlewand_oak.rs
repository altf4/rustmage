pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::enters_you(EntryPredicate::subtypes(&["Forest"])),
            &[Instruction::grow(Subject::Source, 2, 2)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Subtype("Treefolk"),
                ordinal: None,
            },
            &[Instruction::grow(Subject::Source, 2, 2)],
        ),
    ],
    ..CardRules::EMPTY
};
