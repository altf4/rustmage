pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[Instruction::Damage(AmountValue::Stat(StatValue::Count(
            CountFilter {
                zone: CountZone::Battlefield,
                relation: 0,
                kind: 0,
                exclude: 0,
                subtype: Some("Wizard"),
                basic: false,
                other: false,
                cards_only: false,
            },
        )))],
    }],
    ..CardRules::EMPTY
};
