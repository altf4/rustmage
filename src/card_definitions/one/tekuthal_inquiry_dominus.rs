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
                    amount: std::num::NonZeroU16::new(3).unwrap(),
                    bearer_kinds: 1 | 16 | 64,
                },
                filter: SacrificeFilter {
                    source_only: false,
                    other: true,
                    nonland: false,
                    tokens: None,
                    subtype: None,
                    kinds: 1 | 16 | 64,
                    keywords: Keywords::NONE,
                    artifact_enchantment_or_token: false,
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
    extras: &CardExtras {
        replacement_effects: &[TWICE],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
