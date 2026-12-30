const ZOMBIE_ROGUE: Card = Card::from_catalogue_id(5305);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Ward,
            &[Instruction::ward_costs(&[ResolutionCost {
                mana: generic(2),
                ..ResolutionCost::life(AmountValue::Fixed(2))
            }])],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::OncePerTurn(&TriggerCondition::CommittedCrime),
            &[Instruction::create_tapped_tokens(ZOMBIE_ROGUE, 2)],
        ),
    ],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
                CreatureFilter::YOURS.with_subtype("Skeleton"),
                Keywords::MENACE,
            )),
            StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
                CreatureFilter::YOURS.with_subtype("Zombie"),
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
