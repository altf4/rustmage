pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::BLACK),
            &[Instruction::grow(Subject::Attached, -1, -1)],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::RED),
            &[Instruction::prevent_blocking(Subject::Attached)],
        ),
    ],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ATTACHED_CANT_ATTACK],
    }],

    ..CardRules::EMPTY
};
