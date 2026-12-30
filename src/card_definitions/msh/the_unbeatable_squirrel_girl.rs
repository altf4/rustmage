pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfEntersOrAttacks,
        &[Instruction::create_tokens(Card(5304), 1)],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Green; 3])),
        &[Instruction::CreateTokens {
            players: PlayerSet::Controller,
            token: Card(5304),
            amount: AmountValue::Stat(StatValue::Count(CountFilter {
                subtype: Some("Squirrel"),
                ..CountFilter::controlled(0)
            })),
            tapped: false,
        }],
    )],
    ..CardRules::EMPTY
};
