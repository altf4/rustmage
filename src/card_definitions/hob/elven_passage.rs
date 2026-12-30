// Direct typed behavior from Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            sacrifice: true,
            life: 1,
            ..ActivationCost::TAP
        },
        &[
            Instruction::CaptureSearchResult,
            Instruction::search(SearchSpec::to_battlefield(SearchFilter::BasicLand, 1, true)),
            Instruction::BeholdToUntapSearchResult("Elf"),
        ],
    )],
    ..CardRules::EMPTY
};
