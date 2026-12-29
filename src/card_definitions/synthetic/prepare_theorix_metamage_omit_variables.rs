// Omit Variables prepared by Theorix Metamage.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::mill(PlayerSet::Controller, 3)],
    ),
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::BLACK],
        prepared_identity: Some("@prepare/theorix_metamage_omit_variables"),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
