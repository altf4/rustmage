// Pinned Oracle and XMage: a colorless Illusion artifact creature, with Beam Me Up.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::create_tokens(Card(6011), 1)],
    ),
    extras: &CardExtras {
        beam_me_up_cost: Some(ManaCost::with_symbols(3, &[ChoiceColor::Green])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
