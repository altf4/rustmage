pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupBonus {
            filters: &[CreatureFilter::OTHER_YOURS.with_subtype("Dwarf")],
            stats: Stats {
                power: 1,
                toughness: 0,
            },
        }],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ControlledPermanentOfSubtypeBecomesTapped("Dwarf"),
        &[Instruction::create_tokens(Card::from_catalogue_id(5302), 1)],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::SacrificePermanents(5),
                filter: SacrificeFilter {
                    subtype: Some("Treasure"),
                    ..SacrificeFilter::ANY
                },
            }),
            ..ActivationCost::ZERO
        },
        &[Instruction::search(SearchSpec::to_battlefield(
            SearchFilter::AnyOf(&[SearchFilter::Artifact, SearchFilter::Subtype("Dragon")]),
            1,
            false,
        ))],
    )],
    ..CardRules::EMPTY
};
