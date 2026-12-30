pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Object(ObjectTarget {
            kinds: CREATURE_KIND | ARTIFACT_KIND,
            max_mana: 3,
            ..ObjectTarget::YOUR_GRAVEYARD
        })),
        program: &[Instruction::return_targets(ReturnSpec::OWNER)],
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
