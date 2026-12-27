pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::GrantCreatures {
            filter: CreatureFilter {
                relation: -1,
                other: false,
                subtype: Some("Human"),
                keyword: Keywords::NONE,
                attacking: true,
                tokens: None,
                artifact: false,
            },
            keywords: Keywords::FLYING,
        }],
    }],
    ..CardRules::EMPTY
};
