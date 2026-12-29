// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::REACH,
    triggers: &[TriggeredAbility::enters(&[Instruction::surveil(2)])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana_and_tap(ManaCost::with_symbols(
            4,
            &[ChoiceColor::Black, ChoiceColor::Green],
        ))
        .with_self_sacrifice(),
        &[Instruction::CreateTokens {
            players: PlayerSet::Controller,
            token: Card::from_catalogue_id(5244),
            amount: AmountValue::Stat(StatValue::CONTROLLER_GRAVEYARD_CARD_TYPES),
            tapped: false,
        }],
    )],
    ..CardRules::EMPTY
};
