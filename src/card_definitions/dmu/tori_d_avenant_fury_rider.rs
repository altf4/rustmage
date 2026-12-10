const OTHERS_ATTACKING: CreatureFilter = CreatureFilter {
    relation: 0,
    other: true,
    subtype: None,
    keyword: Keywords::NONE,
    attacking: true,
    tokens: None,
    artifact: false,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::VIGILANCE.union(Keywords::TRAMPLE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::GrowCreatures {
                filter: OTHERS_ATTACKING,
                power: 1,
                toughness: 1,
            },
            Instruction::GrantColoredCreatures {
                filter: OTHERS_ATTACKING,
                color: ChoiceColor::Red,
                keywords: Keywords::TRAMPLE,
            },
            Instruction::UntapColoredCreatures {
                filter: OTHERS_ATTACKING,
                color: ChoiceColor::White,
            },
        ],
    }],
    ..CardRules::EMPTY
};
