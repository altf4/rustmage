const OTHERS_ATTACKING: CreatureFilter = CreatureFilter {
    attacking: true,
    ..CreatureFilter::OTHER_YOURS
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::VIGILANCE.union(Keywords::TRAMPLE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::grow_creatures(CreatureSet::Matching(&[OTHERS_ATTACKING]), 1, 1),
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
