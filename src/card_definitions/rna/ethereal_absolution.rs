pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::CreatureGroupBonus {
                filters: &[CreatureFilter::YOURS],
                stats: Stats {
                    power: 1,
                    toughness: 1,
                },
            }],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::CreatureGroupBonus {
                filters: &[CreatureFilter {
                    relation: CastRelation::Opponent,
                    ..CreatureFilter::YOURS
                }],
                stats: Stats {
                    power: -1,
                    toughness: -1,
                },
            }],
        },
    ],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(
            2,
            &[ChoiceColor::White, ChoiceColor::Black],
        )),
        one(TargetRule::graveyard(0, TargetRelation::Opponent)),
        &[
            Instruction::exile_checking_type(CREATURE_KIND),
            Instruction::if_any_counted(1),
            Instruction::create_tokens(Card::from_catalogue_id(5477), 1),
        ],
    )],
    ..CardRules::EMPTY
};
