pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(
            2,
            TargetRule::in_your_graveyard(ARTIFACT_KIND | ENCHANTMENT_KIND),
        ),
        &[Instruction::RETURN_TO_HAND],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(2238)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
