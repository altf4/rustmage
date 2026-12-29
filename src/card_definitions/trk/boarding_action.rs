// Pinned Oracle and XMage: haste Klingon Warrior and graveyard Beam Me Up route.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::create_tokens(Card(6010), 1)],
    ),
    extras: &CardExtras {
        beam_me_up_cost: Some(ManaCost::with_symbols(2, &[ChoiceColor::Red])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
