// Direct typed behavior from the paired Oracle and pinned XMage sources.
const PLUS: ActivatedAbility = ActivatedAbility {
    sorcery: true,
    ..ActivatedAbility::battlefield(
        ActivationCost::loyalty(2),
        TargetPlan::up_to(1, TargetRule::ARTIFACT_OR_CREATURE),
        &[Instruction::Untap(Subject::Targets)],
    )
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    activated: &[
        PLUS,
        ActivatedAbility {
            cost: ActivationCost::loyalty(-3),
            targets: TargetPlan::NONE,
            program: &[Instruction::gain_life(2), Instruction::draw(2)],
            ..PLUS
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-9),
            targets: TargetPlan::NONE,
            program: &[Instruction::ExtraTurn {
                power_up_prohibited: false,
            }],
            ..PLUS
        },
    ],
    ..CardRules::EMPTY
};
