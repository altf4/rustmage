pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_END_STEP,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::If {
                guard: StepGuard::CreatureDied,
                skip: 2,
            },
            Instruction::create_tapped_tokens(Card::from_catalogue_id(8684), 2),
            Instruction::Skip(1),
            Instruction::create_tapped_tokens(Card::from_catalogue_id(8684), 1),
        ],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
                CreatureFilter {
                    subtype: Some("Skeleton"),
                    ..CreatureFilter::YOURS
                },
                Keywords::TRAMPLE,
            )),
            StaticAbilityFragment::ControlledSubtypeAttacksEachCombat("Skeleton"),
            StaticAbilityFragment::CreatureGroupScaling {
                filters: &[CreatureFilter {
                    subtype: Some("Skeleton"),
                    ..CreatureFilter::YOURS
                }],
                value: StatValue::Count(CountFilter {
                    zone: CountZone::Battlefield,
                    relation: 0,
                    kind: 0,
                    exclude: 0,
                    subtype: Some("Skeleton"),
                    basic: false,
                    other: false,
                    cards_only: false,
                }),
                stats: Stats {
                    power: 1,
                    toughness: 0,
                },
            },
            StaticAbilityFragment::CreatureGroupBonus {
                filters: &[CreatureFilter {
                    subtype: Some("Skeleton"),
                    ..CreatureFilter::YOURS
                }],
                stats: Stats {
                    power: -1,
                    toughness: 0,
                },
            },
        ],
    }],

    ..CardRules::EMPTY
};
