pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::SourceCounterKeywords {
            kind: CounterKind::PlusOne,
            minimum: 5,
            keywords: Keywords::LIFELINK,
        }],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CreatureDies {
            relation: CastRelation::You,
            other: true,
            nontoken: true,
            subtype: None,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
            Instruction::IfEventObjectSubtype {
                subtype: "Cleric",
                skip: 3,
            },
            Instruction::MayDraw { skip: 2 },
            Instruction::draw(1),
            Instruction::lose_life(1),
        ],
    }],
    ..CardRules::EMPTY
};
