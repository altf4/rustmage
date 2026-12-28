const THRESHOLD: StatValue = StatValue::AtLeast {
    value: &StatValue::CardsDrawnThisTurn,
    minimum: 2,
};
const BONUS: ScalingModifier = ScalingModifier {
    subject: Subject::Source,
    value: THRESHOLD,
    stats: Stats {
        power: 1,
        toughness: 0,
    },
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::draw(1), Instruction::discard(1)],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::SourceConditionalKeywords {
                condition: THRESHOLD,
                keywords: Keywords::MENACE,
            },
            StaticAbilityFragment::ScalingModifier(BONUS),
        ],
    }],
    ..CardRules::EMPTY
};
