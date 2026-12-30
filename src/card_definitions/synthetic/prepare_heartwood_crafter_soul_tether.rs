// Soul Tether prepared by Heartwood Crafter.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::create_tokens(Card(5438), 1)],
    ),
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::with_symbols(2, &[ChoiceColor::Green])],
        prepared_identity: Some("@prepare/heartwood_crafter_soul_tether"),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
