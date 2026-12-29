// Omit Variables prepared by Paradox Shaper.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::mill(PlayerSet::Controller, 3)],
    ),
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::with_symbols(0, &[ChoiceColor::Black])],
        prepared_identity: Some("@prepare/paradox_shaper_omit_variables"),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
