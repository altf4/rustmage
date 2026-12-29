pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[Instruction::surveil(1)],
    )],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                sacrifice: true,
                ..ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::Green; 2]))
            },
            &[Instruction::CreateTokens {
                players: PlayerSet::Controller,
                token: Card(5325),
                amount: AmountValue::Stat(StatValue::Count(CountFilter {
                    subtype: Some("Elf"),
                    ..CountFilter::in_your_graveyard(0)
                })),
                tapped: false,
            }],
        )
    }],
    ..CardRules::EMPTY
};
