// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::AttachedCharacteristics(&AttachedCharacteristics {
                name: None,
                form: PermanentForm::AddCreatureSubtypes,
                creature_types: &["Spider", "Hero"],
                colors: &[],
                base: None,
            }),
            StaticAbilityFragment::attachment_stats(2, 2),
        ],
    }],
    activated: &[ActivatedAbility::equip(generic(3))],
    ..CardRules::EMPTY
};
