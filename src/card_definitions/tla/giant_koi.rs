// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 7),
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana(generic(3)),
            &[
                Instruction::WaterbendCost(3),
                Instruction::cannot_be_blocked(Subject::Source),
            ],
        ),
        ActivatedAbility::cycling_with(
            generic(2),
            &[Instruction::search(SearchSpec::reveal_to_hand(
                SearchFilter::Subtype("Island"),
                1,
            ))],
        ),
    ],
    ..CardRules::EMPTY
};
