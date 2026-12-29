const ACTIVATION: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(1))
            },
            targets: one(TargetRule::Object(ObjectTarget {
                kinds: ARTIFACT_KIND,
                other: true,
                ..ObjectTarget::ANY
            })),
            program: &[Instruction::Untap(Subject::Targets)],
            ..ACTIVATION
        },
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(3))
            },
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::cannot_be_blocked(Subject::Targets)],
            ..ACTIVATION
        },
    ],
    ..CardRules::EMPTY
};
