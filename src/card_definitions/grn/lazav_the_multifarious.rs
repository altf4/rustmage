pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::surveil(1)],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::ManaValueExactly {
            base: &TargetRule::in_your_graveyard(CREATURE_KIND),
            amount: AmountValue::ChosenX,
            value: None,
        }),
        program: &[
            Instruction::ActivationX,
            Instruction::CopySourceFromGraveyardKeepingNameLegendaryAndActivation {
                blueprint_group: 0,
            },
        ],
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        exhaust: false,
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
