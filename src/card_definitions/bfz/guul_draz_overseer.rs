pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::LANDFALL,
        &[
            Instruction::IfEventObjectSubtype {
                subtype: "Swamp",
                skip: 2,
            },
            Instruction::grow_group(BattlefieldGroup::YOUR_OTHER_CREATURES, 2, 0),
            Instruction::Skip(1),
            Instruction::grow_group(BattlefieldGroup::YOUR_OTHER_CREATURES, 1, 0),
        ],
    )],
    ..CardRules::EMPTY
};
