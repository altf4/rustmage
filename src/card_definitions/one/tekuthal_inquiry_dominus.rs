const TWICE: ReplacementSpec = ReplacementSpec::Proliferate {
    relation: CastRelation::You,
    factor: 2,
    add: 0,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, TWICE)],
    }],
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        cycling: false,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            colored: [0, 2, 0, 0, 0, 0],
            generic: 1,
            mana_component: true,
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::RemoveOtherPermanentCounters {
                    amount: printed_nonzero!(3),
                    bearer_kinds: 1 | 16 | 64,
                },
                filter: SacrificeFilter {
                    kinds: 1 | 16 | 64,
                    ..SacrificeFilter::OTHER_CREATURE
                },
            }),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::PhyrexianActivationCost(ChoiceColor::Blue),
            Instruction::PhyrexianActivationCost(ChoiceColor::Blue),
            Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::Indestructible,
                amount: 1,
            },
        ],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
