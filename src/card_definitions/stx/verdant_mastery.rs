const ALTERNATIVE: ManaCost = ManaCost {
    generic: 3,
    colored: [0, 0, 0, 0, 1, 0],
};
const fn deploy(to_opponent: bool, amount: u16) -> Instruction {
    Instruction::ChooseObjects {
        kind: EffectChoiceKind::DeployRevealedSearchResult {
            to_opponent,
            tapped: true,
        },
        players: PlayerSet::Controller,
        filter: SacrificeFilter {
            keywords: Keywords::NONE,
            source_only: false,
            kinds: 2,
            nonland: false,
            other: false,
            tokens: None,
            artifact_enchantment_or_token: false,
            subtype: None,
        },
        amount,
        optional_skip: None,
    }
}
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::SearchWithoutShuffle(SearchSpec {
                filter: SearchFilter::BasicLand,
                maximum: 4,
                destination: SearchDestination::RememberRevealed,
                tapped: false,
                reveal: true,
            }),
            Instruction::IfPrintedManaAlternative {
                cost: ALTERNATIVE,
                paid: true,
                skip: 1,
            },
            deploy(true, 1),
            deploy(false, 2),
            Instruction::PutRemainingRevealedSearchInHand,
            Instruction::ShuffleAfterSearches,
        ],
    ),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SelfAlternativeManaCost(ALTERNATIVE)],
    }],
    ..CardRules::EMPTY
};
