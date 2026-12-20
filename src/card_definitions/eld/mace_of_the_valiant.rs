pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::AttachmentStatsBySourceStat {
                value: StatValue::SourceCounters(CounterKind::Charge),
                factor: Stats {
                    power: 1,
                    toughness: 1,
                },
            },
            StaticAbilityFragment::AttachmentKeywords(Keywords::VIGILANCE),
        ],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CreatureEntersYou,
        targets: TargetPlan::NONE,
        program: &[Instruction::PutCounters {
            subject: Subject::Source,
            kind: CounterKind::Charge,
            amount: 1,
        }],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            generic: 3,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::creature_you_control()),
        program: &[Instruction::AttachSource],
        cycling: false,
        sorcery: true,
        exhaust: false,
        once_per_turn: false,
    }],
    extras: &CardExtras {
        equipment: Some(EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::VIGILANCE,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
