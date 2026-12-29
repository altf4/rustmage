// Direct Oracle and pinned XMage behavior; gated pending complete interaction validation.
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
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::loyalty(-2),
            &[
                Instruction::may_sacrifice(SacrificeFilter::CREATURE, 1),
                Instruction::create_tokens(Card(5239), 1),
            ],
        )
    }],
    ..CardRules::EMPTY
};
