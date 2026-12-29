// Direct typed behavior from pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FIRST_STRIKE,

    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
                CreatureFilter {
                    subtype: Some("Minotaur"),
                    ..CreatureFilter::OTHER_YOURS
                },
                Keywords::FIRST_STRIKE,
            ))],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::CreatureGroupScaling {
                filters: &[CreatureFilter {
                    subtype: Some("Minotaur"),
                    ..CreatureFilter::YOURS
                }],
                value: StatValue::Not(&StatValue::AtLeast {
                    value: &StatValue::ControllerHandSize,
                    minimum: 2,
                }),
                stats: Stats {
                    power: 2,
                    toughness: 0,
                },
            }],
        },
    ],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        targets: TargetPlan::NONE,
        program: &[Instruction::Discard(PlayerSet::Each, AmountValue::Fixed(1))],
    }],
    ..CardRules::EMPTY
};
