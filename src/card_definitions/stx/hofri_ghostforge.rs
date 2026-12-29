pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
                CreatureFilter {
                    subtype: Some("Spirit"),
                    ..CreatureFilter::YOURS
                },
                Keywords::TRAMPLE.union(Keywords::HASTE),
            )),
            StaticAbilityFragment::CreatureGroupBonus {
                filters: &[CreatureFilter {
                    subtype: Some("Spirit"),
                    ..CreatureFilter::YOURS
                }],
                stats: Stats {
                    power: 1,
                    toughness: 1,
                },
            },
        ],
    }],
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
                nontoken: true,
                ..DepartureRule::YOUR_OTHER_CREATURE_DIES
            }),
            targets: TargetPlan::NONE,
            program: &[Instruction::ExileDeathAndCopyWithLinkedTrigger {
                exceptions: &CopyExceptions {
                    add_spirit_subtype: true,
                    ..CopyExceptions::NONE
                },
                ability: 1,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::CopiedTemplate(&TriggerCondition::SelfLeaves),
            targets: TargetPlan::NONE,
            program: &[Instruction::ReturnLinkedExileToGraveyard],
        },
    ],
    ..CardRules::EMPTY
};
