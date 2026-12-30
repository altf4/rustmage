pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::ManifestDread,
        Instruction::AttachSourceTo(AttachmentRecipient::LastManifested),
    ])],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::attachment_stats(2, 2),
            StaticAbilityFragment::AttachmentKeywords(
                Keywords::DEATHTOUCH.union(Keywords::LIFELINK),
            ),
        ],
    }],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                additional: Some(AdditionalCost::sacrifice(SacrificeFilter::CREATURE)),
                ..ActivationCost::ZERO
            },
            one(TargetRule::YOUR_CREATURE),
            &[Instruction::Equip(EquipMode::Standard)],
        )
    }],
    ..CardRules::EMPTY
};
