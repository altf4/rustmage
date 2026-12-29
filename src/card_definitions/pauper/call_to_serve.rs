pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Filtered {
        base: &TargetRule::CREATURE,
        predicate: &TargetPredicate::WithoutColors(colors::BLACK),
    })),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[
                StaticAbilityFragment::attachment_stats(1, 2),
                StaticAbilityFragment::AttachmentKeywords(Keywords::FLYING),
            ],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Type,
            fragments: &[StaticAbilityFragment::AttachedCharacteristics(
                &AttachedCharacteristics {
                    name: None,
                    form: PermanentForm::AddCreatureSubtypes,
                    creature_types: &["Angel"],
                    colors: &[],
                    base: None,
                },
            )],
        },
    ],
    extras: &CardExtras {
        enchant_restriction: Some(EnchantRestriction::WithoutColors(colors::BLACK)),
        ..CardExtras::EMPTY
    },

    ..CardRules::EMPTY
};
