pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLASH,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::return_controlled(
            SacrificeFilter {
                other: true,
                ..SacrificeFilter::ANY
            },
            Some(0),
        )]),
        TriggeredAbility::untargeted(
            TriggerCondition::LANDFALL,
            &[Instruction::grow(Subject::Source, 1, 0)],
        ),
    ],
    ..CardRules::EMPTY
};
