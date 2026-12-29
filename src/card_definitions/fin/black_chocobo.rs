// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfTransforms,
            &[Instruction::search(SearchSpec::to_battlefield(
                SearchFilter::Land,
                1,
                true,
            ))],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::LANDFALL,
            &[Instruction::grow_group(
                BattlefieldGroup::Matching(&[BattlefieldFilter {
                    subtype: Some("Bird"),
                    ..BattlefieldFilter::YOURS
                }]),
                1,
                0,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
