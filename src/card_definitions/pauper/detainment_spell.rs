pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::White])),
        one(TargetRule::CREATURE),
        &[Instruction::AttachSourceAura],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttachedActivationsProhibited],
    }],

    ..CardRules::EMPTY
};
