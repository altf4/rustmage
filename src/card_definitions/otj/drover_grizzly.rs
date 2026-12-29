pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfAttacksWhileSaddled,
        &[Instruction::grant_group(
            BattlefieldGroup::YOUR_CREATURES,
            Keywords::TRAMPLE,
        )],
    )],
    activated: &[ActivatedAbility::saddle::<1>()],
    ..CardRules::EMPTY
};
