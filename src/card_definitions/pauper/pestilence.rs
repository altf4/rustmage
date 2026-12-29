pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::Any,
            guard: StepGuard::Expression {
                value: StatValue::Count(CountFilter {
                    zone: CountZone::Battlefield,
                    relation: -1,
                    kind: 1,
                    exclude: 0,
                    subtype: None,
                    basic: false,
                    other: false,
                    cards_only: false,
                }),
                minimum: None,
                maximum: Some(0),
            },
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::SacrificeSource],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 0,
            colored: [0, 0, 1, 0, 0, 0],
            mana_component: true,
            ..ActivationCost::ZERO
        },
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        targets: TargetPlan::NONE,
        program: &[Instruction::affect_group(
            BattlefieldGroup::CREATURES,
            BattlefieldGroupEffect::Damage {
                amount: AmountValue::Fixed(1),
                players: GroupDamagePlayers::BeforePermanents(PlayerSet::Each),
                target_amount: 0,
            },
        )],
        sorcery: false,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
