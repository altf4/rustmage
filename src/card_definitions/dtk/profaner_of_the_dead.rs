pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),

    triggers: &[
        TriggeredAbility::EXPLOIT,
        TriggeredAbility::untargeted(
            TriggerCondition::SelfExploits,
            &[Instruction::affect_group(
                BattlefieldGroup::OPPOSING_CREATURES,
                BattlefieldGroupEffect::ReturnToHandBelowSacrificedToughness,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
