pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::LAND)),
    aura: Some(AuraSpec::LAND),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttachmentManaBonus(
            ManaProduction::colored(ChoiceColor::Green, 1),
        )],
    }],
    activated: &[ActivatedAbility {
        guard: ActivationGuard::OwnTurn,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                sacrifice: true,
                ..ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::Green]))
            },
            &[Instruction::create_tokens(Card(5412), 1)],
        )
    }],
    ..CardRules::EMPTY
};
