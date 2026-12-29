const TARGET: TargetRule = TargetRule::Union(&[
    TargetRule::CREATURE,
    TargetRule::Filtered {
        base: &TargetRule::PERMANENT,
        predicate: &TargetPredicate::Subtype("Food"),
    },
]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TARGET)),
    keywords: Keywords::FLASH,
    aura: Some(AuraSpec::CREATURE),
    extras: &CardExtras {
        aura_kind_or_subtype: Some("Food"),
        ..CardExtras::EMPTY
    },
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::AttachedCharacteristics(&AttachedCharacteristics {
                name: None,
                form: PermanentForm::FoodArtifact,
                creature_types: &[],
                colors: &[],
                base: None,
            }),
            StaticAbilityFragment::RemoveAttachedAbilities,
            StaticAbilityFragment::AttachmentActivation {
                ability: 0,
                tap_attachment: false,
            },
        ],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            sacrifice: true,
            ..ActivationCost::mana(generic(2))
        },
        &[Instruction::gain_life(3)],
    )],
    ..CardRules::EMPTY
};
