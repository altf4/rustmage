pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::opposing_permanent(1 | PLANESWALKER_KIND)),
        program: &[Instruction::Damage(AmountValue::Stat(StatValue::Count(
            CountFilter {
                zone: CountZone::Graveyard,
                relation: 0,
                kind: 1,
                exclude: 0,
                subtype: None,
                other: false,
                basic: false,
                cards_only: true,
            },
        )))],
    }],
    ..CardRules::EMPTY
};
