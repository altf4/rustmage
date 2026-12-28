pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Object {
            zone: TargetZone::Graveyard,
            kinds: 17,
            relation: 0,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: 3,
        }),
        program: &[Instruction::ReturnTargets(ReturnSpec::OWNER)],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[
            StaticAbilityFragment::ControlledCreaturesWithManaValueAtMostBonus {
                maximum: 3,
                stats: Stats {
                    power: 1,
                    toughness: 0,
                },
            },
        ],
    }],
    ..CardRules::EMPTY
};
