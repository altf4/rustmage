// Typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::enters(&[Instruction::CreateTokens {
        players: PlayerSet::Controller,
        token: Card::from_catalogue_id(11679),
        amount: AmountValue::Stat(StatValue::Count(CountFilter::in_your_graveyard(
            CREATURE_KIND,
        ))),
        tapped: false,
    }])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter::OTHER_CREATURE)),
            ..ActivationCost::mana(ManaCost::with_symbols(
                0,
                &[ChoiceColor::Black, ChoiceColor::Green],
            ))
        },
        &[Instruction::gain_life(1), Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
