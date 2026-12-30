// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CreatureOrVehicle(CastRelation::Any))),
    aura: Some(AuraSpec::CREATURE),
    extras: &CardExtras {
        aura_kind_or_subtype: Some("Vehicle"),
        ..CardExtras::EMPTY
    },
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Type,
            fragments: &[StaticAbilityFragment::AttachedCharacteristics(
                &AttachedCharacteristics {
                    name: None,
                    form: PermanentForm::AddCreatureIfVehicle,
                    creature_types: &[],
                    colors: &[],
                    base: None,
                },
            )],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Ability,
            fragments: &[
                StaticAbilityFragment::attachment_stats(3, 0),
                StaticAbilityFragment::AttachmentKeywords(Keywords::FIRST_STRIKE),
            ],
        },
    ],
    ..CardRules::EMPTY
};
