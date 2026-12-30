pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfAttacksOrBlocks,
        &[Instruction::grow_group(
            BattlefieldGroup::Creatures(&[CreatureFilter::OTHER_YOURS.with_subtype("Human")]),
            1,
            1,
        )],
    )],
    ..CardRules::EMPTY
};
