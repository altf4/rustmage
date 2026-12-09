// Directly authored from the pinned Oracle and XMage implementation.
const GRAVEYARD_BONUS: ScalingModifier = ScalingModifier {
    subject: Subject::Source,
    value: StatValue::AtLeast {
        value: &StatValue::Count(CountFilter {
            zone: CountZone::Graveyard,
            relation: 1,
            kind: 0,
            exclude: 0,
            subtype: None,
            basic: false,
            other: false,
            cards_only: true,
        }),
        minimum: 8,
    },
    stats: Stats {
        power: 3,
        toughness: 0,
    },
};
const STATIC: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Modify,
    fragments: &[StaticAbilityFragment::ScalingModifier(0, GRAVEYARD_BONUS)],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    keywords: Keywords::MENACE,
    static_groups: STATIC,
    extras: &CardExtras {
        static_ability_groups: STATIC,
        scaling_modifiers: &[GRAVEYARD_BONUS],
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacksOrBlocks,
        targets: TargetPlan::NONE,
        program: &[Instruction::Mill(PlayerSet::Each, MillAmount::Fixed(1))],
    }],
    ..CardRules::EMPTY
};
