pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::CaptureSearchResult,
            Instruction::search(SearchSpec::to_battlefield(
                SearchFilter::AnyOf(&[
                    SearchFilter::Subtype("Vehicle"),
                    SearchFilter::Subtype("Equipment"),
                ]),
                1,
                false,
            )),
            Instruction::IfSearchedCardCheaperThanSacrificed { skip: 1 },
            Instruction::Scry(2),
        ],
    ),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::Sacrifice,
            filter: SacrificeFilter {
                keywords: Keywords::NONE,
                source_only: false,
                kinds: 1 | 16,
                nonland: false,
                other: false,
                tokens: None,
                artifact_enchantment_or_token: false,
                subtype: None,
            },
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
