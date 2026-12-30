pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::FLASH.union(Keywords::FLYING),
    extras: &CardExtras {
        foretell_cost: Some(ManaCost::with_symbols(2, &[ChoiceColor::White])),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::enters(&[Instruction::ChooseObjects {
        kind: EffectChoiceKind::ExileControlledUntilSourceLeaves {
            excluded_subtype: Some("Angel"),
        },
        players: PlayerSet::Controller,
        filter: SacrificeFilter::CREATURE,
        amount: AmountValue::Fixed(0),
        optional_skip: None,
    }])],
    ..CardRules::EMPTY
};
