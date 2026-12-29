// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost::TAP,
            one(TargetRule::graveyard(0, TargetRelation::Any)),
            &[Instruction::EXILE_LINKED],
        ),
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost {
                    tap: true,
                    sacrifice: true,
                    ..ActivationCost::mana(generic(6))
                },
                &[Instruction::ReturnLinkedGhosts],
            )
        },
    ],
    ..CardRules::EMPTY
};
