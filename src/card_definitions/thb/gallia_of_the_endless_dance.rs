const OTHER_SATYRS: CreatureFilter = CreatureFilter {
    relation: 0,
    other: true,
    subtype: Some("Satyr"),
    keyword: Keywords::NONE,
    attacking: false,
    tokens: None,
    artifact: false,
};
const HASTE: KeywordGrant = KeywordGrant {
    filter: OTHER_SATYRS,
    condition: None,
    requires_life_gain: false,
    source_only: false,
    own_turn: false,
    keywords: Keywords::HASTE,
};
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Ability,
    fragments: &[
        StaticAbilityFragment::KeywordGrant(0, HASTE),
        StaticAbilityFragment::CreatureGroupBonus {
            filters: &[OTHER_SATYRS],
            stats: Stats {
                power: 1,
                toughness: 1,
            },
        },
    ],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::HASTE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::When {
            guard: StepGuard::YourTurn,
            event: &TriggerCondition::PlayerAttacksWithAtLeast(3),
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::ControllerHandSize),
                minimum: 1,
                skip: 4,
            },
            Instruction::May { skip: 3 },
            Instruction::DiscardRandomRememberCount(PlayerSet::Controller, 1),
            Instruction::IfAmountAtLeast {
                value: AmountValue::MovedCount,
                minimum: 1,
                skip: 1,
            },
            Instruction::Draw(PlayerSet::Controller, 2),
        ],
    }],
    static_groups: GROUPS,
    extras: &CardExtras {
        static_ability_groups: GROUPS,
        keyword_grants: &[HASTE],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
