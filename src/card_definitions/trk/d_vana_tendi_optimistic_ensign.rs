// Pinned Oracle and complete XMage class; the first target can be any other permanent.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost::TAP,
            one(TargetRule::Object(ObjectTarget {
                other: true,
                ..ObjectTarget::ANY
            })),
            &[Instruction::Untap(Subject::Targets)],
        ),
        ActivatedAbility::untargeted(ActivationCost::mana(generic(3)), &[Instruction::surveil(1)]),
    ],
    ..CardRules::EMPTY
};
