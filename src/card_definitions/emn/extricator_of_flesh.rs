// Typed rules from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
            CreatureFilter::YOURS.with_subtype("Eldrazi"),
            Keywords::VIGILANCE,
        ))],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::SacrificeCreaturesExceptSubtype("Eldrazi"),
                filter: SacrificeFilter::CREATURE,
            }),
            ..ActivationCost::mana_and_tap(generic(2))
        },
        &[Instruction::create_tokens(
            Card::from_catalogue_id(15992),
            1,
        )],
    )],
    ..CardRules::EMPTY
};
