pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::CreatureDied,
            event: &TriggerCondition::YOUR_END_STEP,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayPayMana {
                cost: generic(1),
                skip: 1,
            },
            Instruction::create_tokens(Card::from_catalogue_id(8684), 1),
        ],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupBonus {
            filters: &[
                CreatureFilter {
                    subtype: Some("Skeleton"),
                    ..CreatureFilter::YOURS
                },
                CreatureFilter {
                    subtype: Some("Vampire"),
                    ..CreatureFilter::YOURS
                },
                CreatureFilter {
                    subtype: Some("Zombie"),
                    ..CreatureFilter::YOURS
                },
            ],
            stats: Stats {
                power: 1,
                toughness: 1,
            },
        }],
    }],

    ..CardRules::EMPTY
};
