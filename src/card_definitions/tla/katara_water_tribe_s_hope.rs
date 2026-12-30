pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::VIGILANCE,
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card(5272),
        1,
    )])],
    activated: &[ActivatedAbility {
        guard: ActivationGuard::OwnTurn,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::ZERO),
            &[
                Instruction::WaterbendXCost { minimum: 1 },
                Instruction::SetPermanentGroupBaseStats {
                    filters: &[BattlefieldFilter::YOUR_CREATURE],
                    exclude_source: false,
                    power: Some(ResolvedStatValue::ChosenX),
                    toughness: Some(ResolvedStatValue::ChosenX),
                },
            ],
        )
    }],
    ..CardRules::EMPTY
};
