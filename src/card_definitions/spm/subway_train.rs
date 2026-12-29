// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::may_pay(
            &[ResolutionCost::mana(ManaCost::with_symbols(
                0,
                &[ChoiceColor::Green],
            ))],
            1,
        ),
        Instruction::search(SearchSpec::reveal_to_hand(SearchFilter::BasicLand, 1)),
    ])],
    activated: &[ActivatedAbility::crew::<2>()],
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 3,
            toughness: 1,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
