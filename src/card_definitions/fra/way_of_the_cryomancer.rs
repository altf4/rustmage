// Direct Oracle and pinned XMage behavior; gated pending integration tests.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[
            Instruction::EnsureJaceToken,
            Instruction::EmpowerJace(AmountValue::Fixed(5)),
        ]),
        TriggeredAbility::DELAYED_SPELL_COPY,
    ],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledPlaneswalkerActivation(0)],
    }],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::loyalty(-3),
            &[Instruction::CopyNextInstantSorcery { ability: 1 }],
        )
    }],
    ..CardRules::EMPTY
};
