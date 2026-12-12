const ANOTHER_CREATURE: SacrificeFilter = SacrificeFilter {
    kinds: 1,
    nonland: false,
    source_only: false,
    other: true,
    subtype: None,
    tokens: None,
    artifact_enchantment_or_token: false,
    keywords: Keywords::NONE,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Sacrificed {
            filter: ANOTHER_CREATURE,
            own_turn: false,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::PutCounters {
            subject: Subject::Source,
            kind: CounterKind::PlusOne,
            amount: 1,
        }],
    }],
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        cycling: false,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            colored: [0, 0, 1, 1, 0, 0],
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::Sacrifice,
                filter: ANOTHER_CREATURE,
            }),
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GrantKeywords {
            subject: Subject::Source,
            keywords: Keywords::MENACE,
        }],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
