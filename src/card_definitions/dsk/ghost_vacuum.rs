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
                ActivationCost::mana_and_tap(generic(6)).with_self_sacrifice(),
                &[Instruction::ReturnLinkedGhosts],
            )
        },
    ],
    ..CardRules::EMPTY
};
