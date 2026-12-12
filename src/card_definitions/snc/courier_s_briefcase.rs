const TREASURE_MANA: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cycling: false,
    exhaust: false,
    once_per_turn: false,
    sorcery: false,
    cost: ActivationCost {
        tap: true,
        sacrifice: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[Instruction::AddMana(ManaProduction::Choice {
        mask: 31,
        amount: 1,
    })],
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokens {
            token: Card(7240),
            amount: 1,
            tapped: false,
        }],
    }],
    activated: &[
        TREASURE_MANA,
        ActivatedAbility {
            cost: ActivationCost {
                colored: [1, 1, 1, 1, 1, 0],
                mana_component: true,
                ..TREASURE_MANA.cost
            },
            program: &[Instruction::Draw(PlayerSet::Controller, 3)],
            ..TREASURE_MANA
        },
    ],
    ..CardRules::EMPTY
};
