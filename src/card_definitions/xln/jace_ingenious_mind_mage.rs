const LOYALTY: ActivatedAbility = ActivatedAbility {
    sorcery: true,
    ..ActivatedAbility::untargeted(ActivationCost::ZERO, &[])
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            cost: ActivationCost::loyalty(1),
            program: &[Instruction::draw(1)],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(1),
            program: &[Instruction::affect_group(
                BattlefieldGroup::YOUR_CREATURES,
                BattlefieldGroupEffect::UNTAP,
            )],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-9),
            targets: TargetPlan::up_to(3, TargetRule::CREATURE),
            program: &[Instruction::GainControl {
                subject: Subject::Targets,
                controller: PlayerSet::Controller,
            }],
            ..LOYALTY
        },
    ],
    ..CardRules::EMPTY
};
