pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            generic: 5,
            colored: [0, 0, 1, 0, 0, 0],
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::RollDice(DiceRollSpec::D20),
            Instruction::IfDieResult {
                minimum: 1,
                maximum: 20,
                skip: 1,
            },
            Instruction::LoseLife(PlayerSet::Opponent, 2),
            Instruction::IfDieResult {
                minimum: 10,
                maximum: 20,
                skip: 1,
            },
            Instruction::GainLife(PlayerSet::Controller, 2),
            Instruction::IfDieResult {
                minimum: 20,
                maximum: 20,
                skip: 1,
            },
            Instruction::CreateTokens {
                token: Card::from_catalogue_id(5302),
                amount: 2,
                tapped: false,
            },
        ],
        sorcery: false,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],

    ..CardRules::EMPTY
};
