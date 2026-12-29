const INCUBATOR: TargetRule = TargetRule::Filtered {
    base: &TargetRule::Filtered {
        base: &TargetRule::your_permanent(0),
        predicate: &TargetPredicate::Subtype("Incubator"),
    },
    predicate: &TargetPredicate::Token,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SourceCombatDamagePlayerOrBattle,
        targets: TargetPlan::up_to(1, INCUBATOR),
        program: &[Instruction::TransformTarget],
    }],
    ..CardRules::EMPTY
};
