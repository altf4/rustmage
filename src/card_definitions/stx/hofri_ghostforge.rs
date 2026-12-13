const SPIRIT_BONUS: StaticModifier = StaticModifier {
    own_turn: false,
    requires_life_gain: false,
    filter: CreatureFilter {
        relation: 0,
        other: false,
        subtype: Some("Spirit"),
        keyword: Keywords::NONE,
        attacking: false,
        tokens: None,
        artifact: false,
    },
    stats: Stats {
        power: 1,
        toughness: 1,
    },
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::ControlledSubtypeKeywords {
                subtype: "Spirit",
                keywords: Keywords::TRAMPLE.union(Keywords::HASTE),
            },
            StaticAbilityFragment::StaticModifier(0, SPIRIT_BONUS),
        ],
    }],
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::CreatureDies {
                relation: CastRelation::You,
                other: true,
                nontoken: true,
                subtype: None,
            },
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
    extras: &CardExtras {
        static_modifiers: &[SPIRIT_BONUS],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
