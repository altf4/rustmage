pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[
        TriggeredAbility::enters(&[Instruction::DrawForOwnLibraryEntry {
            normal: 1,
            library: 2,
        }]),
        TriggeredAbility::untargeted(
            TriggerCondition::SelfTargeted {
                relation: CastRelation::Any,
                spells_only: true,
            },
            &[Instruction::ShuffleSourceIntoOwnerLibrary],
        ),
    ],
    ..CardRules::EMPTY
};
