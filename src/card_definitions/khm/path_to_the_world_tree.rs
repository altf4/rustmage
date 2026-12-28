pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::BasicLand,
            1,
        ))],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            mana_component: true,
            generic: 2,
            colored: [1, 1, 1, 1, 1, 0],
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Player {
                opponent_only: true,
            }),
            TargetSpec {
                rule: TargetRule::Creature,
                min: 0,
                max: 1,
            },
        ]),
        program: &[
            Instruction::GainLife(PlayerSet::Controller, 2),
            Instruction::Draw(PlayerSet::Controller, 2),
            Instruction::LoseLife(PlayerSet::Targeted, 2),
            Instruction::SelectGroup(1),
            Instruction::Damage(2),
            Instruction::CreateTokens {
                token: Card::from_catalogue_id(5414),
                amount: 1,
                tapped: false,
            },
        ],
        sorcery: false,
        once_per_turn: false,
        exhaust: false,
        cycling: false,
    }],
    ..CardRules::EMPTY
};
