const CONTROLLED: BattlefieldFilter = BattlefieldFilter::YOURS;
const VALLEY: &[BattlefieldFilter] = &[
    BattlefieldFilter {
        subtype: Some("Bird"),
        ..CONTROLLED
    },
    BattlefieldFilter {
        subtype: Some("Frog"),
        ..CONTROLLED
    },
    BattlefieldFilter {
        subtype: Some("Otter"),
        ..CONTROLLED
    },
    BattlefieldFilter {
        subtype: Some("Rat"),
        ..CONTROLLED
    },
];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Noncreature,
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::grow_group(BattlefieldGroup::Matching(VALLEY), 1, 1),
            Instruction::affect_group(
                BattlefieldGroup::Matching(VALLEY),
                BattlefieldGroupEffect::UNTAP,
            ),
        ],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CastTiming(CastFilter::Noncreature)],
    }],
    ..CardRules::EMPTY
};
