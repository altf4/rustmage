pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    keywords: Keywords::DEATHTOUCH.union(Keywords::HASTE),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfAttacks,
            guard: StepGuard::at_most(
                StatValue::Tokens(CountFilter {
                    subtype: Some("Devil"),
                    ..CountFilter::controlled(0)
                }),
                0,
            ),
        },
        &[Instruction::CreateTokensAttacking {
            token: Card::from_catalogue_id(7236),
            amount: AmountValue::Fixed(1),
            tapped: true,
        }],
    )],
    ..CardRules::EMPTY
};
