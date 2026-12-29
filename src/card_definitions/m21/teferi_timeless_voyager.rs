const LOYALTY: ActivatedAbility = ActivatedAbility {
    sorcery: true,
    ..ActivatedAbility::untargeted(ActivationCost::ZERO, &[])
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            cost: ActivationCost::loyalty(1),
            program: &[Instruction::draw(1)],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-3),
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::PutTargetsInLibrary(LibraryPosition::TOP)],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-8),
            targets: one(TargetRule::OPPONENT),
            program: &[Instruction::PhaseOutTargetPlayerCreaturesUntilNextTurnEnd],
            ..LOYALTY
        },
    ],
    ..CardRules::EMPTY
};
