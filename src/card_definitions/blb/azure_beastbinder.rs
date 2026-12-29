pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::VIGILANCE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CannotBeBlockedByCreaturesWithPowerAtLeast(2)],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::up_to(1, TargetRule::opposing_permanent(1 | 16 | 64)),
        program: &[
            Instruction::RemoveAbilitiesAndSetCreatureBaseUntilNextTurn {
                power: 2,
                toughness: 2,
            },
        ],
    }],
    ..CardRules::EMPTY
};
