pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::GrowFilteredScaled {
            filter: CountFilter {
                zone: CountZone::Battlefield,
                relation: 0,
                kind: 0,
                exclude: 0,
                subtype: Some("Human"),
                basic: false,
                other: true,
                cards_only: false,
            },
            amount: AmountValue::Fixed(1),
            power: 1,
            toughness: 0,
        }],
    }],
    ..CardRules::EMPTY
};
