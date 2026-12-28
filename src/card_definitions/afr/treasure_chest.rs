pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            generic: 4,
            mana_component: true,
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::RollDice(DiceRollSpec::D20),
            Instruction::IfDieResult {
                minimum: 1,
                maximum: 1,
                skip: 1,
            },
            Instruction::LoseLife(PlayerSet::Controller, 3),
            Instruction::IfDieResult {
                minimum: 2,
                maximum: 9,
                skip: 1,
            },
            Instruction::CreateTokens {
                token: Card::from_catalogue_id(5302),
                amount: 5,
                tapped: false,
            },
            Instruction::IfDieResult {
                minimum: 10,
                maximum: 19,
                skip: 2,
            },
            Instruction::GainLife(PlayerSet::Controller, 3),
            Instruction::Draw(PlayerSet::Controller, 3),
            Instruction::IfDieResult {
                minimum: 20,
                maximum: 20,
                skip: 1,
            },
            Instruction::search_required(SearchSpec {
                filter: SearchFilter::Any,
                maximum: 1,
                destination: SearchDestination::HandOrBattlefieldIfArtifact,
                tapped: false,
                reveal: false,
            }),
        ],
        sorcery: false,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
