const THRESHOLD: StatValue = StatValue::AtLeast {
    value: &StatValue::DistinctManaValues(CountFilter {
        zone: CountZone::Graveyard,
        relation: 0,
        kind: 0,
        exclude: 0,
        subtype: None,
        basic: false,
        other: false,
        cards_only: true,
    }),
    minimum: 5,
};
const BONUS: ScalingModifier = ScalingModifier {
    subject: Subject::Source,
    value: THRESHOLD,
    stats: Stats {
        power: 2,
        toughness: 2,
    },
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::Mill(PlayerSet::Controller, MillAmount::Fixed(2)),
            Instruction::Draw(PlayerSet::Controller, 1),
        ],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::SourceConditionalKeywords {
                condition: THRESHOLD,
                keywords: Keywords::DEATHTOUCH,
            },
            StaticAbilityFragment::ScalingModifier(0, BONUS),
        ],
    }],
    extras: &CardExtras {
        scaling_modifiers: &[BONUS],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
