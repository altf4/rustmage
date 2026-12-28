pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            generic: 0,
            colored: [0, 0, 0, 0, 0, 0],
            mana_component: false,
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::damage_players(PlayerSet::Controller, 2),
            Instruction::ExileTopLibraryRememberLinked {
                players: PlayerSet::Controller,
                amount: AmountValue::Fixed(1),
            },
            Instruction::GrantExiledResultPlay { next_turn: false },
        ],
        sorcery: true,
        once_per_turn: false,
        exhaust: false,
        cycling: false,
        guard: ActivationGuard::Always,
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PlayCardExiledWithSource,
        targets: TargetPlan::NONE,
        program: &[Instruction::TransformSource],
    }],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
