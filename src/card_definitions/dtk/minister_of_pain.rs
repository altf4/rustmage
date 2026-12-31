pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[
        TriggeredAbility::EXPLOIT,
        TriggeredAbility::untargeted(
            TriggerCondition::SelfExploits,
            &[Instruction::grow_group(
                BattlefieldGroup::OPPOSING_CREATURES,
                -1,
                -1,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
