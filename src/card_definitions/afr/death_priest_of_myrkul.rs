pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::You,
            guard: StepGuard::CreatureDied,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayPayMana {
                cost: generic(1),
                skip: 1,
            },
            Instruction::CreateTokens {
                token: Card::from_catalogue_id(8684),
                amount: 1,
                tapped: false,
            },
        ],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupBonus {
            filters: &[
                CreatureFilter {
                    relation: 0,
                    other: false,
                    subtype: Some("Skeleton"),
                    keyword: Keywords::NONE,
                    attacking: false,
                    tokens: None,
                    artifact: false,
                },
                CreatureFilter {
                    relation: 0,
                    other: false,
                    subtype: Some("Vampire"),
                    keyword: Keywords::NONE,
                    attacking: false,
                    tokens: None,
                    artifact: false,
                },
                CreatureFilter {
                    relation: 0,
                    other: false,
                    subtype: Some("Zombie"),
                    keyword: Keywords::NONE,
                    attacking: false,
                    tokens: None,
                    artifact: false,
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
