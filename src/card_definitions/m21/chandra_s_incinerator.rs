pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::TRAMPLE,
    extras: &CardExtras {
        cost_reductions: &[SpellReduction {
            source_only: true,
            filter: CastFilter::Any,
            turn: CostTurn::Any,
            guard: StepGuard::Always,
            amount: SpellReductionAmount::Stat {
                value: StatValue::OpponentNoncombatDamageReceivedThisTurn,
                factor: 1,
            },
        }],
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PlayerDamaged {
            subject: DamageSubject::ControlledNoncombatSources,
            combat_only: false,
            opponent_only: true,
            one_or_more: false,
        },
        targets: one(TargetRule::DamagedPlayerObject {
            zone: TargetZone::Battlefield,
            kinds: 1 | 64,
        }),
        program: &[Instruction::DamageScaled(AmountValue::DamageEventAmount)],
    }],
    ..CardRules::EMPTY
};
