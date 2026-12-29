pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Union(&[
            TargetRule::OPPONENT,
            object(PLANESWALKER_KIND),
        ])),
        program: &[Instruction::Damage(AmountValue::Stat(StatValue::Count(
            CountFilter {
                zone: CountZone::Battlefield,
                relation: 0,
                kind: 1,
                exclude: 0,
                subtype: None,
                basic: false,
                other: false,
                cards_only: false,
            },
        )))],
    }],
    ..CardRules::EMPTY
};
