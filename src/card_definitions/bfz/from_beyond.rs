pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[Instruction::create_tokens(Card(15990), 1)],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Green]))
            .with_self_sacrifice(),
        &[Instruction::search(SearchSpec {
            filter: SearchFilter::Subtype("Eldrazi"),
            maximum: 1,
            destination: SearchDestination::Hand,
            tapped: false,
            reveal: true,
        })],
    )],
    extras: &CardExtras {
        devoid: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
