pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 2),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            generic: 3,
            colored: [0, 0, 0, 0, 1, 0],
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::RollDice(DiceRollSpec::D20),
            Instruction::IfDieResult {
                minimum: 1,
                maximum: 9,
                skip: 1,
            },
            Instruction::PutSourceOnLibraryTop {
                origin: TargetZone::Graveyard,
            },
            Instruction::IfDieResult {
                minimum: 10,
                maximum: 19,
                skip: 1,
            },
            Instruction::ReturnSourceToHand(TargetZone::Graveyard),
            Instruction::IfDieResult {
                minimum: 20,
                maximum: 20,
                skip: 1,
            },
            Instruction::ReturnSourceToBattlefield { tapped: true },
        ],
        sorcery: false,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],

    ..CardRules::EMPTY
};
