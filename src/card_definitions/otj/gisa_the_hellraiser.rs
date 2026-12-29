const ZOMBIE_ROGUE: Card = Card::from_catalogue_id(5305);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Ward,
            targets: TargetPlan::NONE,
            program: &[Instruction::CounterRelatedUnlessPayManaLife {
                cost: generic(2),
                life: 2,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::OncePerTurn(&TriggerCondition::CommittedCrime),
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tapped_tokens(ZOMBIE_ROGUE, 2)],
        },
    ],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
                CreatureFilter {
                    subtype: Some("Skeleton"),
                    ..CreatureFilter::YOURS
                },
                Keywords::MENACE,
            )),
            StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
                CreatureFilter {
                    subtype: Some("Zombie"),
                    ..CreatureFilter::YOURS
                },
                Keywords::MENACE,
            )),
            StaticAbilityFragment::CreatureGroupBonus {
                filters: &[
                    CreatureFilter::YOURS.with_subtype("Skeleton"),
                    CreatureFilter::YOURS.with_subtype("Zombie"),
                ],
                stats: Stats {
                    power: 1,
                    toughness: 1,
                },
            },
        ],
    }],
    ..CardRules::EMPTY
};
