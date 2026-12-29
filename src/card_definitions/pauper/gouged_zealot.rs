pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::REACH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfAttacks,
            guard: StepGuard::Expression {
                value: StatValue::CardTypes(CountFilter {
                    zone: CountZone::Graveyard,
                    relation: 0,
                    kind: 0,
                    exclude: 0,
                    subtype: None,
                    other: false,
                    basic: false,
                    cards_only: true,
                }),
                minimum: Some(4),
                maximum: None,
            },
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::damage_group(
            &[BattlefieldFilter::OPPOSING_CREATURE],
            AmountValue::Fixed(1),
        )],
    }],
    ..CardRules::EMPTY
};
