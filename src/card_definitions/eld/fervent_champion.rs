const PRINTED: Keywords = Keywords::FIRST_STRIKE.union(Keywords::HASTE);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: PRINTED,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::Filtered {
                base: &TargetRule::OTHER_CREATURE_YOU_CONTROL,
                predicate: &TargetPredicate::Attacking,
            },
            predicate: &TargetPredicate::Subtype("Knight"),
        }),
        program: &[Instruction::grow(Subject::Targets, 1, 0)],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::EquipTargetReduction(3)],
    }],
    ..CardRules::EMPTY
};
