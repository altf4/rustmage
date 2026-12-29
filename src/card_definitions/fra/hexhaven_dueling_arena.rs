// Direct Oracle behavior with incarnation-safe attack history.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost {
                    tap: true,
                    ..ActivationCost::mana(generic(2))
                },
                one(TargetRule::Filtered {
                    base: &TargetRule::CREATURE,
                    predicate: &TargetPredicate::AttackedThisTurn,
                }),
                &[Instruction::Prepare {
                    subject: Subject::Targets,
                }],
            )
        },
        ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(4))
            },
            one(TargetRule::CREATURE),
            &[Instruction::Prepare {
                subject: Subject::Targets,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
