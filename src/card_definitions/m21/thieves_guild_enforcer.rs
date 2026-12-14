const BONUS: ScalingModifier = ScalingModifier {
    subject: Subject::Source,
    value: EIGHT_CARDS,
    stats: Stats {
        power: 2,
        toughness: 1,
    },
};

const EIGHT_CARDS: StatValue = StatValue::AtLeast {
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
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfOrOtherSubtypeEntersYou("Rogue"),
        targets: TargetPlan::NONE,
        program: &[Instruction::Mill(PlayerSet::Opponent, MillAmount::Fixed(2))],
    }],
    static_groups: &[
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::SourceConditionalKeywords {
                condition: EIGHT_CARDS,
                keywords: Keywords::DEATHTOUCH,
            }],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::ScalingModifier(0, BONUS)],
        },
    ],
    extras: &CardExtras {
        scaling_modifiers: &[BONUS],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
