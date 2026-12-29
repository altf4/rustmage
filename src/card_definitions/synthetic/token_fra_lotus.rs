// Pinned FRA Lotus token; gated pending integration and rules tests.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::TAP
        },
        &[Instruction::AddMana(ManaProduction::any_color(3))],
    )],
    deck_limit: None,
    ..CardRules::EMPTY
};
