pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Filtered {
        base: &TargetRule::PERMANENT,
        predicate: &TargetPredicate::Subtype("Mountain"),
    })),
    aura: Some(AuraSpec {
        kinds: 0,
        relation: CastRelation::Any,
    }),
    extras: &CardExtras {
        aura_kind_or_subtype: Some("Mountain"),
        ..CardExtras::EMPTY
    },
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::AttachedCharacteristics(&AttachedCharacteristics {
                name: None,
                form: PermanentForm::AddCardTypes(CREATURE_KIND),
                creature_types: &["Giant"],
                colors: &[ChoiceColor::Red],
                base: Some((7, 7)),
            }),
            StaticAbilityFragment::AttachmentKeywords(Keywords::HASTE),
        ],
    }],
    ..CardRules::EMPTY
};
