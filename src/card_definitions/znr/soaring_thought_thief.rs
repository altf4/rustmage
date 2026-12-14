const OPPONENT_GRAVEYARD: StatValue = StatValue::Count(CountFilter {
    zone: CountZone::Graveyard,
    relation: 1,
    kind: 0,
    exclude: 0,
    subtype: None,
    basic: false,
    other: false,
    cards_only: true,
});
const INTRINSIC: Keywords = Keywords::FLASH.union(Keywords::FLYING);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: INTRINSIC,
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::IntrinsicKeywords(INTRINSIC)],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::CreatureGroupScaling {
                filters: &[CreatureFilter {
                    relation: 0,
                    other: false,
                    subtype: Some("Rogue"),
                    keyword: Keywords::NONE,
                    attacking: false,
                    tokens: None,
                    artifact: false,
                }],
                value: StatValue::AtLeast {
                    value: &OPPONENT_GRAVEYARD,
                    minimum: 8,
                },
                stats: Stats {
                    power: 1,
                    toughness: 0,
                },
            }],
        },
    ],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledSubtypeAttackDeclaration("Rogue"),
        targets: TargetPlan::NONE,
        program: &[Instruction::Mill(PlayerSet::Opponent, MillAmount::Fixed(2))],
    }],
    ..CardRules::EMPTY
};
