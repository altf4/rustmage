pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Landwalk(BasicLandType::Island)],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacksDefendingPlayer,
        targets: one(TargetRule::DEFENDING_CREATURE),
        program: &[
            Instruction::may(1),
            Instruction::ExileUntilSourceLeaves(ExileFollowUp::None),
        ],
    }],
    ..CardRules::EMPTY
};
