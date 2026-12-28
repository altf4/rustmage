const CAST_SACRIFICE: SacrificeFilter = SacrificeFilter {
    kinds: 1 | 32,
    ..SacrificeFilter::ANY
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 5),
    keywords: Keywords::FLYING.union(Keywords::TRAMPLE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::Sacrifice,
                players: PlayerSet::Opponent,
                filter: SacrificeFilter {
                    kinds: 32,
                    tokens: Some(false),
                    ..CAST_SACRIFICE
                },
                amount: 1,
                optional_skip: None,
            },
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::Sacrifice,
                players: PlayerSet::Opponent,
                filter: SacrificeFilter {
                    kinds: 1,
                    tokens: Some(false),
                    ..CAST_SACRIFICE
                },
                amount: 1,
                optional_skip: None,
            },
        ],
    }],
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost::sacrifice(CAST_SACRIFICE)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
