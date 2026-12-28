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
        additional_cost: Some(AdditionalCost::sacrifice(
            SacrificeFilter::ARTIFACT_OR_CREATURE,
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
