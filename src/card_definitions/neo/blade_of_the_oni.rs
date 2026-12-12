pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    keywords: Keywords::MENACE,
    activated: &ActivatedAbility::reconfigure(ManaCost {
        generic: 2,
        colored: [0, 0, 2, 0, 0, 0],
    }),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::AttachedCharacteristics(&AttachedCharacteristics {
                name: None,
                form: PermanentForm::AddCreatureSubtypesAndColors,
                creature_types: &["Demon"],
                colors: &[ChoiceColor::Black],
                base: Some((5, 5)),
            }),
            StaticAbilityFragment::AttachmentKeywords(Keywords::MENACE),
        ],
    }],
    extras: &CardExtras {
        equipment: Some(EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::MENACE,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
