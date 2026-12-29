pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::OPPOSING_CREATURE,
            min: 2,
            max: 2,
        }),
        &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::DamageAmongTargetGroup {
                    group: 0,
                    amount: 5,
                },
                players: PlayerSet::Opponent,
                filter: SacrificeFilter::CREATURE,
                amount: AmountValue::Fixed(1),
                optional_skip: None,
            },
            Instruction::GrantKeywordsToUnchosenTargets {
                group: 0,
                keywords: Keywords::CANT_BLOCK,
            },
        ],
    ),
    ..CardRules::EMPTY
};
