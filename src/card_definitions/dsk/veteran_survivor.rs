const LINKED_THRESHOLD: StatValue = StatValue::AtLeast {
    value: &StatValue::LinkedExileCardCount,
    minimum: 3,
};
const BOOST: ScalingModifier = ScalingModifier {
    subject: Subject::Source,
    value: LINKED_THRESHOLD,
    stats: Stats {
        power: 3,
        toughness: 3,
    },
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SURVIVAL,
        targets: TargetPlan::up_to(1, TargetRule::graveyard(0, TargetRelation::Any)),
        program: &[Instruction::ExileTargetsLinkedToSource],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::SourceConditionalKeywords {
                condition: LINKED_THRESHOLD,
                keywords: Keywords::HEXPROOF,
            },
            StaticAbilityFragment::ScalingModifier(BOOST),
        ],
    }],
    ..CardRules::EMPTY
};
