const SOUL_BONUS: ScalingModifier = ScalingModifier {
    subject: Subject::Attached,
    value: StatValue::SourceCounters(CounterKind::Soul),
    stats: Stats {
        power: 1,
        toughness: 1,
    },
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(0, SOUL_BONUS)],
    }],
    extras: &CardExtras {
        equipment: Some(EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::NONE,
        }),
        fixed_entry_counters: &[(CounterKind::Soul, 1)],
        scaling_modifiers: &[SOUL_BONUS],
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AttachedCreatureDies,
        targets: TargetPlan::NONE,
        program: &[Instruction::PutCounters {
            subject: Subject::Source,
            kind: CounterKind::Soul,
            amount: 1,
        }],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 1,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::creature_you_control()),
        program: &[Instruction::AttachSource],
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        sorcery: true,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
