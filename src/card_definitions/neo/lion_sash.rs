const RECONFIGURE: [ActivatedAbility; 2] = ActivatedAbility::reconfigure(generic(2));
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                colored: [1, 0, 0, 0, 0, 0],
                mana_component: true,
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::graveyard(0, TargetRelation::Any)),
            program: &[
                Instruction::exile_checking_type(PERMANENT_KINDS),
                Instruction::if_any_counted(1),
                Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
            ],
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            sorcery: false,
            cycling: false,
            exhaust: false,
            once_per_turn: false,
        },
        RECONFIGURE[0],
        RECONFIGURE[1],
    ],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::AttachmentStatsBySourceStat {
            value: StatValue::SourceCounters(CounterKind::PlusOne),
            factor: Stats {
                power: 1,
                toughness: 1,
            },
        }],
    }],
    ..CardRules::EMPTY
};
