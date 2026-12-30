// Omit Variables prepared by Void Extrapolator.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::mill(PlayerSet::Controller, 3)],
    ),
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::BLACK],
        prepared_identity: Some("@prepare/void_extrapolator_omit_variables"),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
