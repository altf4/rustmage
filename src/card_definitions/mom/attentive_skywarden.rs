const INCUBATOR: TargetRule = TargetRule::Filtered {
    base: &TargetRule::Filtered {
        base: &TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 0,
            relation: 0,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        },
        predicate: &TargetPredicate::Subtype("Incubator"),
    },
    predicate: &TargetPredicate::Token,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SourceCombatDamagePlayerOrBattle,
        targets: TargetPlan::Single(TargetSpec {
            rule: INCUBATOR,
            min: 0,
            max: 1,
        }),
        program: &[Instruction::TransformTarget],
    }],
    ..CardRules::EMPTY
};
