pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::at_least(
            StatValue::Count(CountFilter {
                subtype: Some("Oko"),
                ..CountFilter::controlled(PLANESWALKER_KIND)
            }),
            1,
        ),
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(generic(8)),
            &[Instruction::SetBaseStats {
                subject: Subject::Source,
                power: Some(10),
                toughness: Some(10),
            }],
        )
    }],
    ..CardRules::EMPTY
};
