pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::in_your_graveyard(CREATURE_KIND)),
        &[Instruction::RETURN_TO_HAND],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost::with_symbols(4, &[ChoiceColor::Black])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
