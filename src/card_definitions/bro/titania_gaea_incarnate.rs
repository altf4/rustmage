// Direct typed behavior from complete pinned Oracle and XMage sources.
const LANDS: StatExpr = StatExpr {
    value: StatValue::Count(CountFilter {
        zone: CountZone::Battlefield,
        relation: 0,
        kind: 2,
        exclude: 0,
        subtype: None,
        basic: false,
        other: false,
        cards_only: false,
    }),
    multiplier: 1,
    offset: 0,
};
const STATS: DynamicStats = DynamicStats {
    power: Some(LANDS),
    toughness: Some(LANDS),
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    keywords: Keywords::REACH
        .union(Keywords::VIGILANCE)
        .union(Keywords::TRAMPLE)
        .union(Keywords::HASTE),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Cda,
        fragments: &[StaticAbilityFragment::DynamicStats(0, STATS)],
    }],
    extras: &CardExtras {
        meld_face: true,
        dynamic_stats: Some(STATS),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnOwnedGraveyardLandsTapped],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            mana_component: true,
            generic: 3,
            colored: [0, 0, 0, 0, 1, 0],
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 2,
            relation: 0,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        program: &[
            Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::PlusOne,
                amount: 4,
            },
            Instruction::AnimateTargets(AnimationSpec {
                artifact: false,
                creature_types: AnimationCreatureTypes::Additional(&["Elemental"]),
                base: Some((0, 0)),
                keywords: Keywords::HASTE,
                duration: AnimationDuration::Permanent,
            }),
        ],
        sorcery: false,
        once_per_turn: false,
        exhaust: false,
        cycling: false,
    }],
    deck_limit: None,
    ..CardRules::EMPTY
};
