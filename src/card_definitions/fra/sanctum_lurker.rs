// Authored from pinned Oracle and official release notes; pinned XMage class unavailable.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::EnsureJaceToken,
        Instruction::EmpowerJace(AmountValue::Fixed(1)),
    ])],
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::ControlledPlaneswalkersSurviveZeroLoyalty],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::ControlledPlaneswalkerActivation(0)],
        },
    ],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::loyalty(2),
            &[
                Instruction::damage_players(PlayerSet::Opponent, 1),
                Instruction::gain_life(1),
            ],
        )
    }],
    ..CardRules::EMPTY
};
