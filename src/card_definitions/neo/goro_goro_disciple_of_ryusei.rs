pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            cost: ActivationCost {
                generic: 0,
                colored: [0, 0, 0, 1, 0, 0],
                mana_component: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::grant_group(
                BattlefieldGroup::YOUR_CREATURES,
                Keywords::HASTE,
            )],
            guard: ActivationGuard::Always,
            sorcery: false,
            cycling: false,
            exhaust: false,
            once_per_turn: false,
        },
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            cost: ActivationCost {
                generic: 3,
                colored: [0, 0, 0, 2, 0, 0],
                mana_component: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card::from_catalogue_id(7497), 1)],
            guard: ActivationGuard::StatAtLeast {
                value: StatValue::ControlledAttackingModifiedCreatures,
                minimum: 1,
            },
            sorcery: false,
            cycling: false,
            exhaust: false,
            once_per_turn: false,
        },
    ],
    ..CardRules::EMPTY
};
