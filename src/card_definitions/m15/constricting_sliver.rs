pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::ControlledCreatureSubtypeEntryTrigger {
                subtype: "Sliver",
                ability: 0,
            },
        ],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Granted(&TriggerCondition::SelfEnters),
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[
            Instruction::may(1),
            Instruction::ExileUntilSourceLeaves(ExileFollowUp::None),
        ],
    }],
    ..CardRules::EMPTY
};
