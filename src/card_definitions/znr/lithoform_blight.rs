pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::LAND)),
    aura: Some(AuraSpec::LAND),
    triggers: &[TriggeredAbility::enters(&[Instruction::draw(1)])],
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::untargeted(
            ActivationCost {
                life: 1,
                ..ActivationCost::TAP
            },
            &[Instruction::AddMana(ManaProduction::any_color(1))],
        ),
    ],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::ClearAttachedLandSubtypes,
            StaticAbilityFragment::RemoveAttachedAbilities,
            StaticAbilityFragment::AttachmentManaActivation(0),
            StaticAbilityFragment::AttachmentManaActivation(1),
        ],
    }],
    ..CardRules::EMPTY
};
