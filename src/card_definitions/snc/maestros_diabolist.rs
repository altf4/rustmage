pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    keywords: Keywords::DEATHTOUCH.union(Keywords::HASTE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfAttacks,
            guard: StepGuard::Expression {
                value: StatValue::Tokens(CountFilter {
                    subtype: Some("Devil"),
                    ..CountFilter::controlled(0)
                }),
                minimum: None,
                maximum: Some(0),
            },
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokensAttacking {
            token: Card::from_catalogue_id(7236),
            amount: AmountValue::Fixed(1),
            tapped: true,
        }],
    }],
    ..CardRules::EMPTY
};
