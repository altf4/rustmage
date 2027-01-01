pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 5),
    keywords: Keywords::INDESTRUCTIBLE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::SourceNoncreatureBelowDevotion {
            colors: colors::BLACK | colors::RED,
            minimum: 7,
        }],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::OPPONENT_UPKEEP,
        &[
            Instruction::MayPayCosts {
                payer: PlayerSet::Active,
                costs: &[ResolutionCost {
                    objects: Some(ResolutionObjectCost {
                        cost: AdditionalCost::sacrifice(SacrificeFilter::CREATURE),
                        count: 1,
                    }),
                    ..ResolutionCost::FREE
                }],
                skip: 1,
            },
            Instruction::Skip(1),
            Instruction::damage_players(PlayerSet::Active, 2),
        ],
    )],
    ..CardRules::EMPTY
};
