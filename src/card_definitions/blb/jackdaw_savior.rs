pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
            keywords: Keywords::FLYING,
            ..DepartureRule::SELF_OR_YOUR_CREATURE_DIES
        }),
        targets: one(TargetRule::Filtered {
            base: &TargetRule::in_your_graveyard(CREATURE_KIND),
            predicate: &TargetPredicate::ManaValueLessThanEvent { other: true },
        }),
        program: &[Instruction::return_targets(ReturnSpec::OWNER)],
    }],
    ..CardRules::EMPTY
};
