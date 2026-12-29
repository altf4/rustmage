pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_END_STEP,
        &[
            Instruction::If {
                guard: StepGuard::CreatureDied,
                skip: 2,
            },
            Instruction::create_tapped_tokens(Card::from_catalogue_id(8684), 2),
            Instruction::Skip(1),
            Instruction::create_tapped_tokens(Card::from_catalogue_id(8684), 1),
        ],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
                CreatureFilter::YOURS.with_subtype("Skeleton"),
                Keywords::TRAMPLE,
            )),
            StaticAbilityFragment::ControlledSubtypeAttacksEachCombat("Skeleton"),
            StaticAbilityFragment::CreatureGroupScaling {
                filters: &[CreatureFilter::YOURS.with_subtype("Skeleton")],
                value: StatValue::Count(CountFilter {
                    subtype: Some("Skeleton"),
                    ..CountFilter::controlled(0)
                }),
                stats: Stats {
                    power: 1,
                    toughness: 0,
                },
            },
            StaticAbilityFragment::CreatureGroupBonus {
                filters: &[CreatureFilter::YOURS.with_subtype("Skeleton")],
                stats: Stats {
                    power: -1,
                    toughness: 0,
                },
            },
        ],
    }],

    ..CardRules::EMPTY
};
