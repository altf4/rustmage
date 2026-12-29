pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    keywords: Keywords::MENACE,
    activated: &ActivatedAbility::reconfigure(ManaCost::with_symbols(2, &[ChoiceColor::Black; 2])),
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
    ..CardRules::EMPTY
};
