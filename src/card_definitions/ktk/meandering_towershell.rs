pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 9),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Landwalk(BasicLandType::Island)],
    }],
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfAttacks,
            &[Instruction::ExileSourceUntilNextTurnAttackers { ability: 1 }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::ReturnDelayedExilesAttacking],
        ),
    ],
    ..CardRules::EMPTY
};
