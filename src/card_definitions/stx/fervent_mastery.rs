const ALTERNATIVE: ManaCost = ManaCost {
    generic: 2,
    colored: [0, 0, 0, 2, 0, 0],
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::IfPrintedManaAlternative {
                cost: ALTERNATIVE,
                paid: true,
                skip: 1,
            },
            Instruction::DiscardThenDraw {
                players: PlayerSet::Opponent,
                count: DiscardCount::UpTo(AmountValue::Stat(StatValue::OpponentHandSize)),
                bonus: 0,
            },
            Instruction::search(SearchSpec {
                filter: SearchFilter::Any,
                maximum: 3,
                destination: SearchDestination::Hand,
                tapped: false,
                reveal: false,
            }),
            Instruction::DiscardRandom(PlayerSet::Controller, 3),
        ],
    ),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SelfAlternativeManaCost(ALTERNATIVE)],
    }],
    ..CardRules::EMPTY
};
