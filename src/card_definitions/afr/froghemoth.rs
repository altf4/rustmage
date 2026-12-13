pub(in crate::cards) const RULES: CardRules = CardRules {
    keywords: Keywords::TRAMPLE.union(Keywords::HASTE),
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PlayerDamaged {
            subject: DamageSubject::Source,
            combat_only: true,
            opponent_only: false,
            one_or_more: false,
        },
        targets: TargetPlan::Single(TargetSpec {
            rule: TargetRule::DamagedPlayerObject {
                zone: TargetZone::Graveyard,
                kinds: 0,
            },
            min: 0,
            max: usize::MAX,
        }),
        program: &[
            Instruction::UpToTargets(AmountValue::DamageEventAmount),
            Instruction::ExileTargetsRemember,
            Instruction::PutCountersScaled {
                subject: Subject::Source,
                kind: CounterKind::PlusOne,
                amount: AmountValue::MilledCardKinds {
                    any: 1,
                    excluded: 0,
                },
            },
            Instruction::GainLifeScaled(
                PlayerSet::Controller,
                AmountValue::MilledCardKinds {
                    any: 0,
                    excluded: 1,
                },
            ),
        ],
    }],
    ..CardRules::EMPTY
};
