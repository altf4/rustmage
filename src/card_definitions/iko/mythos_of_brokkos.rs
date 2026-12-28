pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::ManaSpentOfColor(ChoiceColor::Blue),
                minimum: 1,
                skip: 2,
            },
            Instruction::IfAmountAtLeast {
                value: AmountValue::ManaSpentOfColor(ChoiceColor::Black),
                minimum: 1,
                skip: 1,
            },
            Instruction::search_required(SearchSpec {
                filter: SearchFilter::Any,
                maximum: 1,
                destination: SearchDestination::Graveyard,
                tapped: false,
                reveal: false,
            }),
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::ReturnUpToGraveyardToHand {
                    kinds: 1 | 2 | 16 | 32 | 64 | 256,
                },
                players: PlayerSet::Controller,
                filter: SacrificeFilter {
                    keywords: Keywords::NONE,
                    source_only: false,
                    kinds: 0,
                    nonland: false,
                    other: false,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                    subtype: None,
                },
                amount: 2,
                optional_skip: None,
            },
        ],
    ),
    ..CardRules::EMPTY
};
