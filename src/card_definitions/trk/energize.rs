// Pinned Oracle and XMage: one opponent-controlled creature; Beam uses the shared cast route.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPOSING_CREATURE),
        &[Instruction::RETURN_TO_HAND],
    ),
    extras: &CardExtras {
        beam_me_up_cost: Some(ManaCost::with_symbols(3, &[ChoiceColor::Blue])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
