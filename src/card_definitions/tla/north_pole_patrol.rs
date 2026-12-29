// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost::TAP,
            one(TargetRule::Object(ObjectTarget {
                other: true,
                ..ObjectTarget::YOURS
            })),
            &[Instruction::Untap(Subject::Targets)],
        ),
        ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(3))
            },
            one(TargetRule::OPPOSING_CREATURE),
            &[
                Instruction::WaterbendCost(3),
                Instruction::Tap(Subject::Targets),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
