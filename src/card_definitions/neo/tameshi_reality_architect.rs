pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            colored: [1, 0, 0, 0, 0, 0],
            mana_component: true,
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::ReturnToHand,
                filter: SacrificeFilter::LAND,
            }),
            ..ActivationCost::ZERO
        },
        guard: ActivationGuard::Always,
        sorcery: true,
        once_per_turn: false,
        exhaust: false,
        cycling: false,
        targets: one(TargetRule::ManaValueAtMost {
            base: &TargetRule::Object {
                zone: TargetZone::Graveyard,
                kinds: 16 | 32,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            amount: AmountValue::ChosenX,
            maximum: None,
        }),
        program: &[
            Instruction::ActivationX,
            Instruction::ReturnTargets(ReturnSpec::OWNER),
        ],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OncePerTurn(
            &TriggerCondition::NoncreaturePermanentsReturnedToHand,
        ),
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
    }],

    ..CardRules::EMPTY
};
