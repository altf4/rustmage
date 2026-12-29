// Direct typed rules from the pinned Oracle and XMage sources.
const SPIDERS: CountFilter = CountFilter {
    subtype: Some("Spider"),
    ..CountFilter::controlled(0)
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::create_tokens(Card(5544), 1),
            Instruction::GainLife(
                PlayerSet::Controller,
                AmountValue::Stat(StatValue::Count(SPIDERS)),
            ),
        ],
    }],
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::CreatureGroupBonus {
                filters: &[CreatureFilter {
                    subtype: Some("Spider"),
                    ..CreatureFilter::YOURS
                }],
                stats: Stats {
                    power: 1,
                    toughness: 1,
                },
            }],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[
                StaticAbilityFragment::ControlledSubtypeCannotBeBlockedByKeyword {
                    subtype: "Spider",
                    blocker_keyword: Keywords::DEFENDER,
                },
            ],
        },
    ],
    ..CardRules::EMPTY
};
