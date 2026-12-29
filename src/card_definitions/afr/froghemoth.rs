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
        targets: TargetPlan::up_to(
            usize::MAX,
            TargetRule::graveyard(0, TargetRelation::DamagedPlayer),
        ),
        program: &[
            Instruction::UpToTargets(AmountValue::DamageEventAmount),
            Instruction::ExileTargetsRemember,
            Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::PlusOne,
                amount: AmountValue::MilledCardKinds {
                    any: 1,
                    excluded: 0,
                },
            },
            Instruction::GainLife(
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
