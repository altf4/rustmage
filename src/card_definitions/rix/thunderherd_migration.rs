// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::search(SearchSpec::to_battlefield(
            SearchFilter::BasicLand,
            1,
            true,
        ))],
    ),
    extras: &CardExtras {
        reveal_hand_subtype_or_pay: Some(RevealHandSubtypeCost {
            subtype: "Dinosaur",
            fallback_generic: 1,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
