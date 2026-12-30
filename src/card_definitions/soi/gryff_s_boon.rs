pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::AttachmentKeywords(Keywords::FLYING),
            StaticAbilityFragment::attachment_stats(1, 0),
        ],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::White])),
            one(TargetRule::CREATURE),
            &[Instruction::ReturnSourceAuraAttached],
        )
    }],
    ..CardRules::EMPTY
};
