pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
                CreatureFilter::YOURS.with_subtype("Spirit"),
                Keywords::TRAMPLE.union(Keywords::HASTE),
            )),
            StaticAbilityFragment::CreatureGroupBonus {
                filters: &[CreatureFilter::YOURS.with_subtype("Spirit")],
                stats: Stats {
                    power: 1,
                    toughness: 1,
                },
            },
        ],
    }],
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::BattlefieldDeparture(DepartureRule {
                nontoken: true,
                ..DepartureRule::YOUR_OTHER_CREATURE_DIES
            }),
            &[Instruction::ExileDeathAndCopyWithLinkedTrigger {
                exceptions: &CopyExceptions {
                    add_spirit_subtype: true,
                    ..CopyExceptions::NONE
                },
                ability: 1,
            }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::CopiedTemplate(&TriggerCondition::SelfLeaves),
            &[Instruction::ReturnLinkedExileToGraveyard],
        ),
    ],
    ..CardRules::EMPTY
};
