pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::OwnedCommanderCreatureTrigger { ability: 0 },
            StaticAbilityFragment::OwnedCommanderCreatureTrigger { ability: 1 },
        ],
    }],
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Granted(&TriggerCondition::SelfEnters),
            &[Instruction::draw(1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Granted(&TriggerCondition::SelfLeaves),
            &[Instruction::draw(1)],
        ),
    ],
    ..CardRules::EMPTY
};
