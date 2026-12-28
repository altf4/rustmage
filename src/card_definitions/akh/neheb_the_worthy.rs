// Direct typed behavior from pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FIRST_STRIKE,

    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::ControlledSubtypeUnionKeywords {
                subtypes: &["Minotaur"],
                creature_only: false,
                legendary: false,
                other: true,
                keywords: Keywords::FIRST_STRIKE,
            }],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::ConditionalCreatureModifier {
                condition: StatValue::Not(&StatValue::AtLeast {
                    value: &StatValue::ControllerHandSize,
                    minimum: 2,
                }),
                modifier: StaticModifier {
                    own_turn: false,
                    requires_life_gain: false,
                    filter: CreatureFilter {
                        relation: 0,
                        other: false,
                        subtype: Some("Minotaur"),
                        keyword: Keywords::NONE,
                        attacking: false,
                        tokens: None,
                        artifact: false,
                    },
                    stats: Stats {
                        power: 2,
                        toughness: 0,
                    },
                },
            }],
        },
    ],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SourceCombatDamageToPlayer,
        targets: TargetPlan::NONE,
        program: &[Instruction::Discard(PlayerSet::Each, 1)],
    }],
    ..CardRules::EMPTY
};
