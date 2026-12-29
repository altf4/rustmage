// Complete pinned Oracle and XMage obligations.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::TAP
        },
        &[
            Instruction::CaptureSearchResult,
            Instruction::search(SearchSpec::to_battlefield(SearchFilter::BasicLand, 1, true)),
            Instruction::UntapSearchResultIfLandsAtLeast(4),
        ],
    )],
    ..CardRules::EMPTY
};
