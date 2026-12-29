// Gated typed behavior; static loyalty grant requires full integration validation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::EnsureJaceToken,
        Instruction::EmpowerJace(AmountValue::Fixed(5)),
    ])],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledPlaneswalkerActivation(0)],
    }],
    activated: &[ActivatedAbility::loyalty(
        -2,
        TargetPlan::NONE,
        &[
            Instruction::create_tokens(Card(5298), 1),
            Instruction::surveil(1),
        ],
    )],
    ..CardRules::EMPTY
};
