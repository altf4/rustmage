pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::REACH,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[Instruction::mill(PlayerSet::Controller, 1)],
    )],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(ManaCost::with_symbols(
                2,
                &[ChoiceColor::Blue, ChoiceColor::Green],
            ))
            .with_self_sacrifice(),
            &[Instruction::CreateTokens {
                players: PlayerSet::Controller,
                token: Card(5249),
                amount: AmountValue::Stat(StatValue::Count(CountFilter {
                    cards_only: false,
                    ..CountFilter::in_your_graveyard(CREATURE_KIND)
                })),
                tapped: false,
            }],
        )
    }],
    ..CardRules::EMPTY
};
