const ALTERNATIVE: ManaCost = ManaCost {
    generic: 2,
    colored: [2, 0, 0, 0, 0, 0],
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::IfPrintedManaAlternative {
                cost: ALTERNATIVE,
                paid: true,
                skip: 5,
            },
            Instruction::MayForPlayer {
                player: PlayerSet::Opponent,
                skip: 4,
            },
            Instruction::MayForPlayer {
                player: PlayerSet::Opponent,
                skip: 2,
            },
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::ReturnToHand,
                players: PlayerSet::Opponent,
                filter: SacrificeFilter {
                    nonland: true,
                    ..SacrificeFilter::ANY
                },
                amount: AmountValue::Fixed(2),
                optional_skip: None,
            },
            Instruction::Skip(1),
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::ReturnToHand,
                players: PlayerSet::Opponent,
                filter: SacrificeFilter {
                    nonland: true,
                    ..SacrificeFilter::ANY
                },
                amount: AmountValue::Fixed(1),
                optional_skip: None,
            },
            Instruction::affect_group(
                BattlefieldGroup::Matching(&[BattlefieldFilter::NONLAND]),
                BattlefieldGroupEffect::Destroy,
            ),
        ],
    ),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SelfAlternativeManaCost(ALTERNATIVE)],
    }],
    ..CardRules::EMPTY
};
