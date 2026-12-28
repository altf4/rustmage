pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                other: true,
                subtype: Some("Phyrexian"),
                ..SacrificeFilter::ANY
            })),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::PutCounters {
            subject: Subject::Source,
            kind: CounterKind::PlusOne,
            amount: 1,
        }],
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        exhaust: false,
        cycling: false,
        sorcery: false,
        once_per_turn: false,
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokensEnteringWithCounters {
            token: Card::from_catalogue_id(6068),
            amount: 1,
            kind: CounterKind::PlusOne,
            counters: AmountValue::DeathEventPower,
        }],
    }],
    ..CardRules::EMPTY
};
