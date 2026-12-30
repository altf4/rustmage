pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::PlayerHexproof,
            StaticAbilityFragment::ControlledSubtypeUnionKeywords {
                subtypes: &["Human"],
                creature_only: false,
                other: false,
                legendary: false,
                keywords: Keywords::HEXPROOF,
            },
        ],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::ExileGraveyard,
                filter: SacrificeFilter::ANY,
            }),
            ..ActivationCost::mana(ManaCost {
                generic: 2,
                ..ManaCost::ZERO
            })
        },
        &[Instruction::create_tokens(Card::from_catalogue_id(5241), 1)],
    )],
    ..CardRules::EMPTY
};
