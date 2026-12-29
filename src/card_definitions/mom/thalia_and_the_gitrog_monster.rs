pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FIRST_STRIKE.union(Keywords::DEATHTOUCH),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::AdditionalLandPlays(1)],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[
                StaticAbilityFragment::OpponentEntryTapped(1),
                StaticAbilityFragment::OpponentNonbasicLandsEnterTapped,
            ],
        },
    ],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::sacrifice(
                PlayerSet::Controller,
                SacrificeFilter {
                    kinds: CREATURE_KIND | LAND_KIND,
                    ..SacrificeFilter::ANY
                },
                1,
            ),
            Instruction::draw(1),
        ],
    }],
    ..CardRules::EMPTY
};
